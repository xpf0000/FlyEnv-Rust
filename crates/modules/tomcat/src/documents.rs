mod observe;
#[cfg(any(windows, test))]
pub(super) mod windows;
pub use observe::{DocumentState, Observe};
#[cfg(any(windows, test))]
pub(crate) type Edits = BTreeMap<String, files::windows::Revision>;
#[cfg(not(any(windows, test)))]
pub(crate) type Edits = ();

use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use flyenv_shared::Error;
use serde::Serialize;
use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::Write,
};

const CONFIG_FILES: [&str; 10] = [
    "catalina.policy",
    "catalina.properties",
    "context.xml",
    "jaspic-providers.xml",
    "jaspic-providers.xsd",
    "tomcat-users.xml",
    "tomcat-users.xsd",
    "logging.properties",
    "web.xml",
    "server.xml",
];
pub(super) fn console_name() -> String {
    #[cfg(windows)]
    return format!("catalina.{}.log", flyenv_platform::paths::local_date());
    #[cfg(unix)]
    "catalina.out".into()
}
pub(super) const MAX_FILE: u64 = 1024 * 1024;

pub(super) fn read_source(path: &Path, root: &Path) -> Result<String> {
    let file = files::checked_private_file(path, root)?;
    if file.metadata()?.len() > MAX_FILE {
        return Err(Error::new(
            "size",
            "Tomcat's configuration must be at most one MiB",
        ));
    }
    Ok(fs::read_to_string(file)?)
}

pub(super) fn write(path: &Path, text: &str) -> Result<()> {
    let mut options = fs::File::options();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)?.write_all(text.as_bytes())?;
    Ok(())
}

fn receipt(data: &Path, major: &str) -> Result<String> {
    if data.canonicalize()? != data || !data.is_dir() {
        return Err(Error::new("ownership", "Tomcat webapps directory changed"));
    }
    let (device, index) = base::directory(data)?;
    Ok(format!("{major}:{device}:{index}\n"))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Documents {
    pub directory: PathBuf,
    pub server: String,
    pub web: String,
    pub access_log: String,
    pub console_log: String,
}

impl TomcatModule {
    pub(super) fn distribution(&self, bin: &Path) -> Result<discovery::Distribution> {
        let entries = lock(&self.verified)?;
        entries
            .get(bin)
            .filter(|value| value.matches())
            .cloned()
            .ok_or_else(|| Error::new("selection", "Select a verified Tomcat installation"))
    }

    // Listing is also valid before an installation has initialized its base.
    pub(super) fn profile_files(
        &self,
        version: Option<&str>,
        bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        let major = version
            .unwrap_or_default()
            .split('.')
            .next()
            .unwrap_or_default();
        if !major.bytes().all(|b| b.is_ascii_digit()) {
            return Err(Error::new("argument", "Invalid Tomcat major version"));
        }
        let base = bin
            .map(|bin| self.chosen(bin))
            .transpose()?
            .flatten()
            .unwrap_or_else(|| {
                self.owner
                    .path
                    .join("profiles")
                    .join(format!("tomcat{major}"))
            });
        if logs {
            return Ok(vec![(
                console_name(),
                base.join("logs").join(console_name()),
            )]);
        }
        let conf = base.join("conf");
        Ok([
            "server.xml",
            "web.xml",
            "context.xml",
            "tomcat-users.xml",
            "logging.properties",
            "catalina.properties",
            "catalina.policy",
        ]
        .into_iter()
        .map(|name| (name.into(), conf.join(name)))
        .collect())
    }

    fn desktop_base(&self, install: &discovery::Distribution) -> Result<Option<PathBuf>> {
        let major = install.version.split('.').next().unwrap_or_default();
        // Host/Run uses catalina.sh, but the old version.bin in the
        // renderer is its startup.sh sibling. This produces a hint only.
        flyenv_core::user_config::desktop_directory(
            &self.owner.path,
            "flyenv-tomcat-server-root",
            &install.home.join(if cfg!(windows) {
                "bin/startup.bat"
            } else {
                "bin/startup.sh"
            }),
            format!("tomcat/tomcat{major}"),
            false,
        )
    }

    pub(super) fn base(&self, install: &discovery::Distribution) -> Result<PathBuf> {
        if let Some(path) = self.chosen(&install.home.join(discovery::LAUNCHER))? {
            return Ok(path);
        }
        if self.desktop_base(install)?.is_some() {
            return Err(Error::new(
                "ownership",
                "Choose the existing CATALINA_BASE for this Tomcat installation",
            ));
        }
        self.private_base(install)
    }

    pub(super) fn display_documents(&self, bin: &Path) -> Result<Documents> {
        if self.chosen(bin)?.is_none()
            && let Some(directory) = self.desktop_base(&self.distribution(bin)?)?
        {
            // Only the chooser can bind the folder and publish file handles.
            return Ok(Documents {
                directory,
                server: String::new(),
                web: String::new(),
                access_log: String::new(),
                console_log: String::new(),
            });
        }
        self.documents(bin)
    }

    pub(super) fn initialize_conf(
        &self,
        install: &discovery::Distribution,
        root: &Path,
    ) -> Result<()> {
        let conf = root.join("conf");
        if !conf.try_exists()? {
            fs::create_dir(&conf)?;
        }
        if conf.canonicalize()? != conf {
            return Err(Error::new("ownership", "Tomcat conf changed"));
        }
        for name in CONFIG_FILES {
            let source = install.home.join("conf").join(name);
            if !source.try_exists()? && !matches!(name, "server.xml" | "web.xml") {
                continue;
            }
            let raw = read_source(&source, &install.home)?;
            let text = if name == "server.xml" {
                server_xml::private_template(&raw)?
            } else {
                raw
            };
            let dest = conf.join(name);
            if !dest.try_exists()? {
                write(&dest, &text)?;
            } else {
                files::checked_private_file(&dest, root)?;
            }
        }

        Ok(())
    }

    pub(super) fn private_base(&self, install: &discovery::Distribution) -> Result<PathBuf> {
        let major = install.version.split('.').next().unwrap_or_default();
        let parent = self.owner.create_subdirectory(Path::new("profiles"))?;
        let target = parent.join(format!("tomcat{major}"));
        if !target.try_exists()? && !target.is_symlink() {
            let stage = tempfile::Builder::new()
                .prefix("base-")
                .tempdir_in(parent)?;
            let root = stage.path();
            for name in ["conf", "logs", "temp", "work", "webapps"] {
                fs::create_dir(root.join(name))?;
            }
            self.initialize_conf(install, root)?;
            write(
                &root.join("base-owner"),
                &receipt(&root.join("webapps"), major)?,
            )?;
            fs::rename(root, &target)?;
        }
        if target.canonicalize()? != target {
            return Err(Error::new("ownership", "Tomcat base directory changed"));
        }
        let owner = read_source(&target.join("base-owner"), &target)?;
        if owner != receipt(&target.join("webapps"), major)? {
            return Err(Error::new(
                "ownership",
                "Tomcat base is owned by another profile",
            ));
        }
        for name in ["conf", "logs", "temp", "work"] {
            let dir = target.join(name);
            if dir.canonicalize()? != dir || !dir.is_dir() {
                return Err(Error::new(
                    "ownership",
                    "A Tomcat base subdirectory changed",
                ));
            }
        }
        Ok(target)
    }

    pub(super) fn snapshot_config(&self, profile: &Path, run: &Path) -> Result<()> {
        fs::create_dir(run.join("conf"))?;
        for name in CONFIG_FILES {
            let path = profile.join("conf").join(name);
            if !path.try_exists()? && !matches!(name, "server.xml" | "web.xml") {
                continue;
            }
            write(&run.join("conf").join(name), &read_source(&path, profile)?)?;
        }
        Ok(())
    }

    pub(super) fn documents(&self, bin: &Path) -> Result<Documents> {
        let install = self.distribution(bin)?;
        let directory = self.base(&install)?;
        let mut key = DefaultHasher::new();
        (bin, &install.version, base::Identity::capture(&directory)?).hash(&mut key);
        let id = key.finish();
        Ok(Documents {
            directory,
            server: format!("{id:x}:server.xml"),
            web: format!("{id:x}:web.xml"),
            access_log: format!("{id:x}:access"),
            #[cfg(unix)]
            console_log: format!("{id:x}:console"),
            #[cfg(windows)]
            console_log: format!("{id:x}:console:{}", flyenv_platform::paths::local_date()),
        })
    }

    fn selected_documents(&self) -> Result<Documents> {
        self.documents(Path::new(&self.get_preferences()?.selected))
    }

    fn document_path<'a>(doc: &'a Documents, kind: Option<&str>) -> Result<(&'a str, PathBuf)> {
        let (target, name) = match kind {
            None => (&doc.server, "server.xml"),
            Some(value) if value == doc.server => (&doc.server, "server.xml"),
            Some(value) if value == doc.web => (&doc.web, "web.xml"),
            _ => {
                return Err(Error::new(
                    "superseded",
                    "The selected Tomcat configuration changed",
                ));
            }
        };
        let path = doc.directory.join("conf").join(name);
        #[cfg(unix)]
        files::checked_private_file(&path, &doc.directory)?;
        Ok((target, path))
    }

    #[cfg(unix)]
    fn configuration(&self, kind: Option<&str>) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let doc = self.selected_documents()?;
        let (target, path) = Self::document_path(&doc, kind)?;
        let mut file = files::read_config(&path, &doc.directory)?;
        file.revision = format!("{target}:{}", file.revision);
        Ok(file)
    }

    fn log_path(doc: &Documents, kind: &str) -> Result<PathBuf> {
        let logs = doc.directory.join("logs");
        #[cfg(windows)]
        if let Some(file) = pinned_console(&doc.console_log, kind) {
            return Ok(logs.join(file));
        }
        #[cfg(unix)]
        if kind == doc.console_log {
            return Ok(logs.join(console_name()));
        }
        if kind == doc.access_log {
            let mut latest = None;
            for entry in fs::read_dir(&logs)? {
                let entry = entry?;
                if entry.file_type()?.is_file()
                    && entry.file_name().to_str().is_some_and(|name| {
                        name.starts_with("localhost_access_log.") && name.ends_with(".txt")
                    })
                    && latest
                        .as_ref()
                        .is_none_or(|previous| entry.path() > *previous)
                {
                    latest = Some(entry.path());
                }
            }
            return Ok(latest.unwrap_or_else(|| logs.join("localhost_access_log.txt")));
        }
        Err(Error::new("superseded", "The selected Tomcat log changed"))
    }
}

#[cfg(unix)]
impl ConfigProvider for TomcatModule {
    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        let _guard = lock(&self.files)?;
        let doc = self.selected_documents()?;
        let (_, file) = Self::document_path(&doc, Some(target))?;
        let path = file.with_extension("xml.default");
        if !path.is_symlink() && !path.try_exists()? {
            return Ok(None);
        }
        read_source(&path, &doc.directory).map(Some)
    }

    fn read(&self) -> Result<ConfigFile> {
        self.configuration(None)
    }

    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        self.configuration(Some(target))
    }

    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let (target, digest) = revision
            .rsplit_once(':')
            .ok_or_else(|| Error::new("conflict", "Expected a Tomcat configuration revision"))?;
        let doc = self.selected_documents()?;
        let (target, path) = Self::document_path(&doc, Some(target))?;
        if target == doc.server {
            server_xml::listeners(text)?;
        } else {
            server_xml::validate_web_xml(text)?;
        }
        let mut saved = files::save_private_config(&path, &doc.directory, text, digest)?;
        saved.revision = format!("{target}:{}", saved.revision);
        Ok(saved)
    }
}

// Windows Logs.vue resolves the date when the page opens. A later poll
// continues to use that file even across midnight. The old token is
// accepted for existing clients, always with the current profile prefix.
#[cfg(any(windows, test))]
fn pinned_console(current: &str, kind: &str) -> Option<String> {
    let (prefix, today) = current.rsplit_once(':')?;
    let date = if kind == prefix {
        today
    } else {
        let (selected, date) = kind.rsplit_once(':')?;
        if selected != prefix {
            return None;
        }
        date
    };
    access_log_date(date).then(|| format!("catalina.{date}.log"))
}

// Tomcat's default AccessLogValve uses .yyyy-MM-dd. Lexical ordering
// only selects the most recent file after excluding lookalikes.
fn access_log_date(date: &str) -> bool {
    if date.len() != 10
        || !date.bytes().enumerate().all(|(i, c)| match i {
            4 | 7 => c == b'-',
            _ => c.is_ascii_digit(),
        })
    {
        return false;
    }
    let (Ok(year), Ok(day)) = (date[..4].parse::<u16>(), date[8..].parse::<u8>()) else {
        return false;
    };
    let days = match &date[5..7] {
        "01" | "03" | "05" | "07" | "08" | "10" | "12" => 31,
        "04" | "06" | "09" | "11" => 30,
        "02" if year.is_multiple_of(400) || year.is_multiple_of(4) && !year.is_multiple_of(100) => {
            29
        }
        "02" => 28,
        _ => return false,
    };
    year > 0 && (1..=days).contains(&day)
}

impl TomcatModule {
    fn log_target(&self, kind: &str) -> Result<(PathBuf, PathBuf)> {
        if let Some(token) = kind.strip_prefix("site:") {
            let (id, name) = token
                .split_once(':')
                .ok_or_else(|| Error::new("selection", "Missing Tomcat site"))?;
            let registered = self.registry()?.read()?.items.into_iter().any(|site| {
                site.id.to_string() == id && site.name.trim().eq_ignore_ascii_case(name)
            });
            if !registered
                || name.is_empty()
                || !name
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b".-".contains(&c))
            {
                return Err(Error::new("superseded", "Tomcat site changed"));
            }
            let root = self.owner.path.join("site-logs").join(id);
            let prefix = format!("{name}-tomcat_access_log.");
            let mut latest = None;
            if root.try_exists()? {
                base::directory(&root)?;
                for entry in fs::read_dir(&root)? {
                    let entry = entry?;
                    if entry.file_type()?.is_file()
                        && entry.file_name().to_str().is_some_and(|file| {
                            file.strip_prefix(&prefix)
                                .and_then(|v| v.strip_suffix(".log"))
                                .is_some_and(access_log_date)
                        })
                        && latest.as_ref().is_none_or(|old| entry.path() > *old)
                    {
                        latest = Some(entry.path());
                    }
                }
            }
            return Ok((
                latest.unwrap_or_else(|| root.join(format!("{name}-tomcat_access_log.log"))),
                root,
            ));
        }
        let doc = self.selected_documents()?;
        Ok((Self::log_path(&doc, kind)?, doc.directory))
    }
}
#[cfg(unix)]
impl LogProvider for TomcatModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        let (path, root) = self.log_target(kind)?;
        files::read_log(&path, &root, kind, cursor)
    }

    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        let (path, root) = self.log_target(kind)?;
        files::clear_module_log(&path, &root, kind, Some(id))
    }

    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        let (path, root) = self.log_target(kind)?;
        files::clear_log(&path, &root, kind)
    }
}
