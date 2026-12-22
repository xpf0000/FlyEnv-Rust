use super::ClickHouseModule;
use flyenv_core::files;
use flyenv_module_api::{
    files::{ConfigFile, LogChunk, LogCursor},
    module::{ConfigProvider, LogProvider},
};
use flyenv_shared::{Error, Result, lock};
use std::{
    fs,
    io::Write,
    path::{Component, Path, PathBuf},
};

const CONFIG: &str = "config.xml";
const USERS: &str = "users.xml";
const USERS_DEFAULT: &str = r#"<clickhouse>
    <profiles>
        <default/>
    </profiles>
    <users>
        <default>
            <password></password>
            <networks>
                <ip>::/0</ip>
            </networks>
            <profile>default</profile>
            <quota>default</quota>
        </default>
    </users>
    <quotas>
        <default/>
    </quotas>
</clickhouse>
"#;
const USERS_LEGACY: &str = r#"<clickhouse>
    <users>
        <default>
            <password></password>
            <networks>
                <ip>::/0</ip>
            </networks>
            <profile>default</profile>
            <quota>default</quota>
        </default>
    </users>
</clickhouse>
"#;

fn xml_path(path: &Path) -> Result<String> {
    let value = path
        .to_str()
        .ok_or_else(|| Error::new("path", "Invalid ClickHouse path"))?;
    Ok(value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;"))
}

fn config_default(root: &Path) -> Result<String> {
    let data = xml_path(&root.join("data"))?;
    let log = xml_path(&root.join("log"))?;
    let users = xml_path(&root.join(USERS))?;
    Ok(format!(
        r#"<clickhouse>
    <logger>
        <level>information</level>
        <log>{log}/server.log</log>
        <errorlog>{log}/server.err.log</errorlog>
        <size>10M</size>
        <count>3</count>
    </logger>
    <http_port>8123</http_port>
    <tcp_port>9000</tcp_port>
    <listen_host>127.0.0.1</listen_host>
    <path>{data}/</path>
    <tmp_path>{data}/tmp/</tmp_path>
    <user_files_path>{data}/user_files/</user_files_path>
    <users_config>{users}</users_config>
    <default_profile>default</default_profile>
</clickhouse>
"#
    ))
}

fn file_name(target: &str) -> Result<&'static str> {
    match target {
        CONFIG => Ok(CONFIG),
        USERS => Ok(USERS),
        _ => Err(Error::new(
            "argument",
            "Unknown ClickHouse configuration file",
        )),
    }
}

pub(super) fn parse_xml(text: &str) -> Result<roxmltree::Document<'_>> {
    let document = roxmltree::Document::parse(text).map_err(|err| Error::new("config", err))?;
    if !matches!(
        document.root_element().tag_name().name(),
        "clickhouse" | "yandex"
    ) {
        return Err(Error::new(
            "config",
            "Expected the ClickHouse XML root element",
        ));
    }
    Ok(document)
}

fn managed_path(root: &Path, value: &str, setting: &str) -> Result<()> {
    let path = root.join(value.trim());
    let relative = path.strip_prefix(root).map_err(|_| {
        Error::new(
            "outsideRoot",
            format!("ClickHouse {setting} must stay in its data directory"),
        )
    })?;
    let mut current = root.to_owned();
    for component in relative.components() {
        let Component::Normal(name) = component else {
            return Err(Error::new(
                "outsideRoot",
                format!("Invalid ClickHouse {setting} path"),
            ));
        };
        current.push(name);
        if current.is_symlink() {
            return Err(Error::new(
                "outsideRoot",
                format!("ClickHouse {setting} contains a symbolic link"),
            ));
        }
    }
    Ok(())
}

pub(super) fn validate_static_xml(document: &roxmltree::Document<'_>) -> Result<()> {
    for node in document.descendants().filter(|n| n.is_element()) {
        if node.has_tag_name("include")
            || node
                .attributes()
                .any(|a| matches!(a.name(), "incl" | "from_env" | "from_zk"))
        {
            return Err(Error::new(
                "config",
                "ClickHouse dynamic XML overrides cannot be verified",
            ));
        }
    }
    Ok(())
}

pub(super) fn validate_locations(document: &roxmltree::Document<'_>, root: &Path) -> Result<()> {
    validate_static_xml(document)?;
    let server = document.root_element();
    let mut seen = std::collections::BTreeSet::new();
    for node in server.children().filter(|node| node.is_element()) {
        let name = node.tag_name().name();
        if matches!(name, "http_port" | "tcp_port" | "path" | "users_config") && !seen.insert(name)
        {
            return Err(Error::new("config", format!("Duplicate ClickHouse {name}")));
        }
        if name == "user_directories"
            || name == "users_config"
                && root.join(node.text().unwrap_or_default().trim()) != root.join(USERS)
        {
            return Err(Error::new("config", "Use the managed ClickHouse users.xml"));
        }
        if matches!(
            name,
            "path"
                | "tmp_path"
                | "user_files_path"
                | "format_schema_path"
                | "access_control_path"
                | "users_config"
                | "include_from"
        ) && let Some(value) = node.text()
        {
            managed_path(root, value, name)?;
        }
        if name == "logger" {
            for path in node
                .children()
                .filter(|child| child.has_tag_name("log") || child.has_tag_name("errorlog"))
            {
                if let Some(value) = path.text() {
                    managed_path(root, value, path.tag_name().name())?;
                }
            }
        }
    }
    Ok(())
}

impl ClickHouseModule {
    pub(super) fn initialize_files(&self) -> Result<()> {
        // Opening the editor must not hide the loss of a previously used store.
        if !lock(&self.data_dirs)?.contains_key(&self.owner.path.join("data")) {
            self.owner.create_subdirectory(Path::new("data"))?;
        }
        self.owner.create_subdirectory(Path::new("log"))?;
        let root = &self.owner.path;
        let config = config_default(root)?;
        for (name, text) in [(CONFIG, config.as_str()), (USERS, USERS_DEFAULT)] {
            for path in [root.join(name), root.join(format!("{name}.default"))] {
                if path.try_exists()? || path.is_symlink() {
                    let current =
                        files::read_config(&files::checked_private_file(&path, root)?, root)?;
                    if name == USERS && current.text.trim() == USERS_LEGACY.trim() {
                        files::save_private_config(&path, root, text, &current.revision)?;
                    }
                } else {
                    let mut staged = tempfile::NamedTempFile::new_in(root)?;
                    staged.write_all(text.as_bytes())?;
                    staged.persist_noclobber(&path).map_err(|err| err.error)?;
                }
            }
        }
        Ok(())
    }

    fn read_file(&self, name: &str) -> Result<ConfigFile> {
        let mut document = files::read_config(&self.owner.path.join(name), &self.owner.path)?;
        document.revision = format!("{name}:{}", document.revision);
        Ok(document)
    }

    const LOGS: [(&'static str, &'static str); 6] = [
        ("server", "log/server.log"),
        ("error", "log/server.err.log"),
        ("start-out", "log/server.start.out.log"),
        ("start-error", "log/server.start.err.log"),
        ("ch-ui-start-out", "ch-ui/log/ch-ui.start.out.log"),
        ("ch-ui-start-error", "ch-ui/log/ch-ui.start.err.log"),
    ];
    pub(super) fn file_inventory(&self, logs: bool) -> Vec<(String, PathBuf)> {
        let paths: &[(&str, &str)] = if logs {
            &Self::LOGS
        } else {
            &[("config", CONFIG), ("users", USERS)]
        };
        paths
            .iter()
            .map(|&(name, path)| (name.into(), self.owner.path.join(path)))
            .collect()
    }
    fn log_path(&self, kind: &str) -> Result<PathBuf> {
        let (_, relative) = Self::LOGS
            .into_iter()
            .find(|(id, _)| *id == kind)
            .ok_or_else(|| Error::new("argument", "Unknown ClickHouse log"))?;
        let path = self.owner.path.join(relative);
        if path.try_exists()? || path.is_symlink() {
            files::checked_private_file(&path, &self.owner.path)?;
        }
        Ok(path)
    }

    pub(super) fn open_log(&self, kind: &str) -> Result<fs::File> {
        let path = self.log_path(kind)?;
        if !path.try_exists()? {
            let staged = tempfile::NamedTempFile::new_in(
                path.parent()
                    .ok_or_else(|| Error::new("log", "Missing log directory"))?,
            )?;
            staged.persist_noclobber(&path).map_err(|err| err.error)?;
        }
        files::append_log_handle(&path, &self.owner.path)
    }
}

impl ConfigProvider for ClickHouseModule {
    fn read(&self) -> Result<ConfigFile> {
        self.read_target(CONFIG)
    }

    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        let name = file_name(target)?;
        let _files = lock(&self.files)?;
        self.initialize_files()?;
        self.read_file(name)
    }

    fn default_text(&self) -> Result<Option<String>> {
        self.default_for_target(CONFIG)
    }

    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        let name = file_name(target)?;
        let _files = lock(&self.files)?;
        self.initialize_files()?;
        let path = self.owner.path.join(format!("{name}.default"));
        Ok(Some(files::read_config(&path, &self.owner.path)?.text))
    }

    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let (target, digest) = revision.split_once(':').ok_or_else(|| {
            Error::new("conflict", "Reload the selected ClickHouse configuration")
        })?;
        let name = file_name(target)?;
        let xml = parse_xml(text)?;
        if name == CONFIG {
            validate_locations(&xml, &self.owner.path)?;
        } else {
            validate_static_xml(&xml)?;
        }
        let _files = lock(&self.files)?;
        let path = self.owner.path.join(name);
        let mut document = files::save_private_config(&path, &self.owner.path, text, digest)?;
        document.revision = format!("{name}:{}", document.revision);
        Ok(document)
    }
}

impl LogProvider for ClickHouseModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        files::read_log(&self.log_path(kind)?, &self.owner.path, kind, cursor)
    }

    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        files::clear_log(&self.log_path(kind)?, &self.owner.path, kind)
    }

    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        files::clear_module_log(&self.log_path(kind)?, &self.owner.path, kind, Some(id))
    }
}

#[test]
fn managed_files_never_migrate_users_or_create_logs() -> Result<()> {
    use flyenv_module_api::module::SoftwareModule;
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let db = ClickHouseModule::new(
        &root,
        std::sync::Arc::new(flyenv_platform::version_cache::VersionCache::new(
            root.clone(),
        )),
        Default::default(),
    )?;
    let dir = root.join("clickhouse");
    fs::write(dir.join(USERS), USERS_LEGACY)?;
    assert_eq!(
        db.managed_files(None, None, false)?,
        vec![
            ("config".into(), dir.join(CONFIG)),
            ("users".into(), dir.join(USERS))
        ]
    );
    let logs = db.managed_files(None, None, true)?;
    assert_eq!(logs.len(), 6);
    assert_eq!(logs[1].1, dir.join("log/server.err.log"));
    assert_eq!(logs[5].1, dir.join("ch-ui/log/ch-ui.start.err.log"));
    assert_eq!(fs::read_to_string(dir.join(USERS))?, USERS_LEGACY);
    for name in [CONFIG, "data", "log", "ch-ui/log", "users.xml.default"] {
        assert!(!dir.join(name).exists());
    }
    Ok(())
}

#[test]
fn legacy_templates_conflicts_and_rotated_log_identity() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let db = ClickHouseModule::new(
        &root,
        std::sync::Arc::new(flyenv_platform::version_cache::VersionCache::new(
            root.clone(),
        )),
        Default::default(),
    )?;
    let dir = root.join("clickhouse");
    for name in [USERS, "users.xml.default"] {
        fs::write(dir.join(name), format!("\n{USERS_LEGACY} "))?;
    }
    let initial = db.read_target(USERS)?;
    assert_eq!(initial.text, USERS_DEFAULT);
    assert_eq!(
        db.default_for_target(USERS)?.as_deref(),
        Some(USERS_DEFAULT)
    );
    let custom = USERS_LEGACY.replace("<users>", "<users><!-- customized -->");
    fs::write(&initial.path, &custom)?;
    assert!(db.save(USERS_DEFAULT, &initial.revision).is_err());
    assert_eq!(db.read_target(USERS)?.text, custom);
    let missing = db.read_log("server", None)?;
    assert!(!missing.exists);
    fs::write(&missing.path, "启动\n")?;
    let first = db.read_log("server", None)?.cursor.unwrap();
    let rotated = dir.join("log/server.log.1");
    fs::rename(&missing.path, &rotated)?;
    fs::write(&missing.path, "新日志\n")?;
    let next = db.read_log("server", Some(&first))?;
    assert!(next.reset);
    assert_eq!(next.text, "新日志\n");
    assert!(db.clear_confirmed("server", &first.id).is_err());
    assert_eq!(fs::read_to_string(&missing.path)?, "新日志\n");
    db.clear_confirmed("server", &next.cursor.unwrap().id)?;
    assert_eq!(fs::metadata(&missing.path)?.len(), 0);
    assert_eq!(fs::read_to_string(rotated)?, "启动\n");
    Ok(())
}
