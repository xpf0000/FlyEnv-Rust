use super::ClickHouseModule;
use flyenv_core::{files, service::OwnedService, web_panel::owned_connection};
use flyenv_module_api::{
    module::ServiceProvider,
    service::{Phase, ServiceAction, ServiceStatus},
};
use flyenv_platform::{command::check_active, process::OwnedProcess};
use flyenv_shared::{Error, Result, lock};
use std::{
    fs,
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener},
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
pub(super) struct Ports {
    pub http: Option<u16>,
    tcp: Option<u16>,
}

impl Ports {
    fn from_config(contents: &str, root: &Path) -> Result<Self> {
        let doc = super::document::parse_xml(contents)?;
        super::document::validate_locations(&doc, root)?;
        // The server merges fragments after reading config.xml. Do not stop a
        // live instance based on settings that the replacement can override.
        for name in ["config.d", "conf.d", "users.d"] {
            let dir = root.join(name);
            if dir.is_symlink() || (dir.try_exists()? && fs::read_dir(&dir)?.next().is_some()) {
                return Err(Error::new(
                    "config",
                    format!(
                        "Move ClickHouse {name} overrides into the managed XML files before starting"
                    ),
                ));
            }
        }
        let port = |key| {
            doc.root_element()
                .children()
                .find(|node| node.has_tag_name(key))
                .map(|node| {
                    node.text()
                        .unwrap_or("")
                        .trim()
                        .parse::<u16>()
                        .ok()
                        .filter(|value| *value != 0)
                        .ok_or_else(|| Error::new("config", format!("Invalid ClickHouse {key}")))
                })
                .transpose()
        };
        let value = Self {
            http: port("http_port")?,
            tcp: port("tcp_port")?,
        };
        if value.http.is_none() && value.tcp.is_none() {
            return Err(Error::new(
                "config",
                "Configure a ClickHouse HTTP or native TCP port",
            ));
        }
        if value.http.is_some() && value.http == value.tcp {
            return Err(Error::new(
                "config",
                "Use separate ClickHouse HTTP and TCP ports",
            ));
        }
        Ok(value)
    }

    fn all(self) -> impl Iterator<Item = u16> {
        [self.http, self.tcp].into_iter().flatten()
    }

    fn probe(self, pid: u32) -> Result<()> {
        if let Some(port) = self.http {
            let mut socket = owned_connection(pid, port)?;
            socket
                .write_all(b"GET /ping HTTP/1.0\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;
            let mut body = Vec::new();
            socket.take(4096).read_to_end(&mut body)?;
            let response = String::from_utf8_lossy(&body);
            if !response.starts_with("HTTP/1.0 200") && !response.starts_with("HTTP/1.1 200") {
                return Err(Error::new(
                    "start",
                    "ClickHouse did not answer its HTTP health check",
                ));
            }
            if !response.contains("\r\n\r\nOk.\n") {
                return Err(Error::new(
                    "start",
                    "ClickHouse did not return its ping response",
                ));
            }
        }
        if let Some(port) = self.tcp {
            owned_connection(pid, port)?;
        }
        Ok(())
    }
}

struct Plan {
    bin: PathBuf,
    config: PathBuf,
    revision: String,
    ports: Ports,
    users_revision: String,
}

pub(super) struct Runtime {
    pub ports: Ports,
    _work: tempfile::TempDir,
}

impl ClickHouseModule {
    // Called under the file lock, before stopping an old server and again
    // before spawning. Keep identities for this module lifetime, never in a
    // copied profile where a legitimate restore will have different inodes.
    fn check_data(&self, contents: &str) -> Result<()> {
        use std::os::unix::fs::MetadataExt;
        let root = &self.owner.path;
        let doc = super::document::parse_xml(contents)?;
        let value = doc
            .root_element()
            .children()
            .find(|n| n.has_tag_name("path"))
            .and_then(|n| n.text())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| Error::new("config", "Specify a managed ClickHouse data path"))?;
        let path = root.join(value);
        let relative = path
            .strip_prefix(root)
            .map_err(|_| Error::new("outsideRoot", "Invalid ClickHouse data path"))?;
        if relative.as_os_str().is_empty() {
            return Err(Error::new(
                "config",
                "Choose a subdirectory for ClickHouse data",
            ));
        }
        let mut known = lock(&self.data_dirs)?;
        let changed = || {
            Error::new(
                "ownership",
                "Restore the original ClickHouse data directory or select a new path in config.xml",
            )
        };
        if !known.contains_key(&path) {
            self.owner.create_subdirectory(relative)?;
        }
        let metadata = path.symlink_metadata().map_err(|_| changed())?;
        let identity = (metadata.dev(), metadata.ino());
        if !metadata.is_dir()
            || path.canonicalize()? != path
            || *known.entry(path).or_insert(identity) != identity
        {
            return Err(changed());
        }
        Ok(())
    }

    fn users_revision(&self) -> Result<String> {
        let root = &self.owner.path;
        let users = files::read_config(
            &files::checked_private_file(&root.join("users.xml"), root)?,
            root,
        )?;
        super::document::validate_static_xml(&super::document::parse_xml(&users.text)?)?;
        Ok(users.revision)
    }

    fn plan(&self, bin: &Path, current: &ServiceStatus) -> Result<Plan> {
        self.verified_installation(bin)?;
        let _files = lock(&self.files)?;
        self.initialize_files()?;
        let config = self.owner.path.join("config.xml");
        let document = files::read_config(&config, &self.owner.path)?;
        let ports = Ports::from_config(&document.text, &self.owner.path)?;
        for port in ports.all() {
            let belongs_to_current = current.pid.is_some_and(|pid| {
                lock(&self.runtime).is_ok_and(|runtime| {
                    runtime
                        .as_ref()
                        .is_some_and(|r| r.ports.all().any(|p| p == port))
                }) && owned_connection(pid, port).is_ok()
            });
            if !belongs_to_current {
                TcpListener::bind((Ipv4Addr::LOCALHOST, port))
                    .map_err(|err| Error::new("port", format!("ClickHouse port {port}: {err}")))?;
            }
        }
        self.check_data(&document.text)?;
        Ok(Plan {
            bin: bin.into(),
            config,
            revision: document.revision,
            users_revision: self.users_revision()?,
            ports,
        })
    }

    pub(super) fn stop_server(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut service = lock(&self.service)?;
            service.check_before_stop(action)?;
            if !service.begin_graceful_stop()? {
                service.request_stop(|_| {
                    Err(Error::new(
                        "ownership",
                        "ClickHouse has no owned foreground process",
                    ))
                })?;
            }
        }
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            if Instant::now() >= deadline {
                return Err(Error::new("stopping", "ClickHouse is still flushing data"));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }

    fn start_server(&self, plan: Plan, mut action: ServiceAction) -> Result<ServiceStatus> {
        let _files = lock(&self.files)?;
        let root = &self.owner.path;
        let config = files::read_config(&files::checked_private_file(&plan.config, root)?, root)?;
        if config.revision != plan.revision || self.users_revision()? != plan.users_revision {
            return Err(Error::new(
                "conflict",
                "ClickHouse configuration changed before launch",
            ));
        }
        Ports::from_config(&config.text, root)?;
        self.check_data(&config.text)?;
        self.verified_installation(&plan.bin)?;
        let home = self.owner.create_subdirectory(Path::new("home"))?;
        let runtime = self.owner.create_subdirectory(Path::new("runtime"))?;
        let work = tempfile::Builder::new()
            .prefix("clickhouse-")
            .tempdir_in(runtime)?;
        let receipt = work.path().join("launched.pid");
        let mut command = Command::new(&plan.bin);
        command
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", home)
            .env("TMPDIR", work.path())
            .env("CLICKHOUSE_WATCHDOG_ENABLE", "0")
            .current_dir(&self.owner.path)
            .arg("server")
            .arg(format!("--config-file={}", plan.config.display()));
        let out = self.open_log("start-out")?;
        let err = self.open_log("start-error")?;
        {
            let mut service = lock(&self.service)?;
            service.require_intent(action)?;
            check_active()?;
            let child = OwnedProcess::start_group(command, out, err, &receipt)?;
            service.starting(&plan.bin);
            if let ServiceAction::RestartSaved { generation } = &mut action {
                *generation = service.observe("ClickHouse")?.generation;
            }
            service.attach(child);
            *lock(&self.runtime)? = Some(Runtime {
                ports: plan.ports,
                _work: work,
            });
        }
        drop(_files);
        let started = self.wait_ready(&receipt, plan.ports, action);
        if let Err(error) = started {
            self.stop_server(ServiceAction::Stop)?;
            lock(&self.service)?.failed(error.message.clone());
            return Err(error);
        }
        started
    }

    fn wait_ready(
        &self,
        receipt: &Path,
        ports: Ports,
        action: ServiceAction,
    ) -> Result<ServiceStatus> {
        let deadline = Instant::now() + Duration::from_secs(45);
        while Instant::now() < deadline {
            check_active()?;
            let status = self.status()?;
            lock(&self.service)?.require_intent(action)?;
            if status.state != Phase::Starting {
                return Err(Error::new(
                    "start",
                    status
                        .error
                        .as_deref()
                        .unwrap_or("ClickHouse stopped during launch"),
                ));
            }
            if let Ok(text) = fs::read_to_string(receipt)
                && let Ok(pid) = text.trim().parse::<u32>()
                && lock(&self.service)?.owns_group_member(pid)
                && ports.probe(pid).is_ok()
            {
                let mut service = lock(&self.service)?;
                service.require_intent(action)?;
                if service.owns_group_member(pid) {
                    service.ready(pid);
                    return Ok(service.observe("ClickHouse")?);
                }
            }
            thread::sleep(Duration::from_millis(85));
        }
        Err(Error::new(
            "start",
            "ClickHouse did not open its configured ports. Review the startup logs.",
        ))
    }
}

impl ServiceProvider for ClickHouseModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut service = lock(&self.service)?;
        let status = service.observe("ClickHouse")?;
        if !service.has_child() {
            *lock(&self.runtime)? = None;
        }
        Ok(status)
    }

    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _operation = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        let before = self.status()?;
        if action == ServiceAction::Stop {
            self.stop_panel()?;
            return self.stop_server(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Select a ClickHouse installation"))?;
        if action == ServiceAction::Start
            && before.state == Phase::Running
            && before.bin.as_deref() == Some(bin)
        {
            self.verified_installation(bin)?;
            return Ok(before);
        }
        let plan = self.plan(bin, &before)?;
        self.stop_panel()?;
        if lock(&self.service)?.has_child() {
            self.stop_server(action)?;
        }
        self.start_server(plan, action)
    }
}

#[test]
fn reject_unverified_effective_settings() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let config = "<clickhouse><http_port>8123</http_port></clickhouse>";
    for extra in [
        "<http_port>8181</http_port>",
        "<user_directories><users_xml><path>/external</path></users_xml></user_directories>",
        "<path from_env='HOME'/>",
        "<include from_zk='/extra'/>",
    ] {
        assert!(
            Ports::from_config(
                &config.replace("</clickhouse>", &format!("{extra}</clickhouse>")),
                root
            )
            .is_err(),
            "{extra}"
        );
    }
    for name in ["config.d", "conf.d", "users.d"] {
        let folder = root.join(name);
        fs::create_dir(&folder)?;
        Ports::from_config(config, root)?;
        fs::write(
            folder.join("override.xml"),
            "<clickhouse><path replace='1'>/outside</path></clickhouse>",
        )?;
        assert!(Ports::from_config(config, root).is_err(), "{name}");
        fs::remove_dir_all(folder)?;
    }
    Ok(())
}

#[test]
fn changed_xml_after_planning_prevents_spawn() -> Result<()> {
    use flyenv_module_api::module::ConfigProvider;
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let db = ClickHouseModule::new(
        &root,
        std::sync::Arc::new(flyenv_platform::version_cache::VersionCache::new(
            root.clone(),
        )),
        Default::default(),
    )?;
    for name in ["users.xml", "config.xml"] {
        let file = db.read_target(name)?;
        let config = db.owner.path.join("config.xml");
        let document = files::read_config(&config, &db.owner.path)?;
        let plan = Plan {
            config,
            bin: root.join("never-spawn"),
            ports: Ports::from_config(&document.text, &db.owner.path)?,
            revision: document.revision,
            users_revision: db.users_revision()?,
        };
        fs::write(file.path, format!("{}\n", file.text))?;
        assert_eq!(
            db.start_server(plan, ServiceAction::Start)
                .unwrap_err()
                .code,
            "conflict"
        );
        assert!(db.status()?.pid.is_none());
    }
    Ok(())
}

#[test]
fn missing_or_replaced_data_is_not_recreated_by_config_reads() -> Result<()> {
    use flyenv_module_api::module::ConfigProvider;
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let db = ClickHouseModule::new(
        &root,
        std::sync::Arc::new(flyenv_platform::version_cache::VersionCache::new(
            root.clone(),
        )),
        Default::default(),
    )?;
    let text = db.read()?.text;
    let data = db.owner.path.join("data");
    let original = db.owner.path.join("original");
    db.check_data(&text)?;
    fs::rename(&data, &original)?;
    assert_eq!(db.read()?.text, text);
    assert!(!data.exists());
    assert!(db.check_data(&text).is_err());
    fs::create_dir(&data)?;
    fs::write(data.join("marker"), "other")?;
    assert!(db.check_data(&text).is_err());
    db.check_data(&text.replace("/data/", "/other/"))?;
    assert!(db.check_data(&text).is_err());
    fs::rename(&data, db.owner.path.join("replacement"))?;
    fs::rename(original, data)?;
    db.check_data(&text)?;
    assert_eq!(
        fs::read_to_string(db.owner.path.join("replacement/marker"))?,
        "other"
    );
    Ok(())
}
