use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use flyenv_platform::version_cache::Fingerprint;
use flyenv_shared::Error;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{io::Write, process::Command, time::Duration};

#[derive(Clone, Copy, Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub(super) enum Document {
    #[default]
    Ini,
    Fpm,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Target {
    pub(super) kind: String,
    series: String,
    socket: PathBuf,
    log_kind: String,
    slow_log_kind: String,
    error_log_kind: String,
}
pub(super) struct Paths {
    pub bin: PathBuf,
    pub dir: PathBuf,
    pub socket: PathBuf,
    pub ini: PathBuf,
    pub fpm: PathBuf,
    pub log: PathBuf,
    id: String,
    pub(super) series: String,
    pub(super) cli: PathBuf,
}
impl Paths {
    fn kind(&self, name: &str) -> String {
        format!("php:{}:{name}", self.id)
    }
    pub fn target(&self, doc: Document) -> Target {
        Target {
            kind: self.kind(if doc == Document::Ini { "ini" } else { "fpm" }),
            series: self.series.clone(),
            socket: self.socket.clone(),
            log_kind: self.kind("log"),
            slow_log_kind: self.kind("slow"),
            error_log_kind: self.kind("error"),
        }
    }
    fn document_for(&self, key: &str) -> Result<Document> {
        if key.is_empty() || key == self.kind("ini") {
            Ok(Document::Ini)
        } else if key == self.kind("fpm") {
            Ok(Document::Fpm)
        } else {
            Err(Error::new(
                "superseded",
                "The PHP document selection changed",
            ))
        }
    }
    fn file(&self, doc: Document) -> &Path {
        if doc == Document::Ini {
            &self.ini
        } else {
            &self.fpm
        }
    }
    pub fn pid(&self) -> PathBuf {
        self.dir.join("var/run/php-fpm.pid")
    }
    fn ini_output(&self, program: &Path, args: &[&str]) -> Option<PathBuf> {
        if !program.is_file() {
            return None;
        }
        let out = flyenv_platform::command::command_output(
            Command::new(program).args(args),
            Duration::from_secs(4),
        )
        .ok()?;
        let text = String::from_utf8(out.stdout).ok()?;
        let path = PathBuf::from(text.trim());
        (out.status.success() && path.is_absolute()).then_some(path)
    }
    fn seed_ini(&self) -> Result<String> {
        // The CLI may use a different configuration than its companion FPM. Read its loaded
        // ini once, then launch FPM with the module's own copy.
        if let Some(path) = self.ini_output(&self.cli, &["-r", "echo php_ini_loaded_file() ?: '';"])
            && path.is_file()
        {
            return files::import_config(&path);
        }
        let suffix = self
            .cli
            .file_name()
            .and_then(|s| s.to_str())
            .and_then(|s| s.strip_prefix("php"))
            .unwrap_or("");
        let config = self.cli.with_file_name(format!("php-config{suffix}"));
        if let Some(path) = self.ini_output(&config, &["--ini-path"]) {
            let path = if path.is_dir() {
                path.join("php.ini")
            } else {
                path
            };
            if path.is_file() {
                return files::import_config(&path);
            }
        }
        Ok(include_str!("php.ini").into())
    }
    pub(super) fn effective_pool(&self, text: &str) -> Result<String> {
        let mut rendered = String::new();
        let mut section = "";
        let mut listen = false;
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                rendered.push_str(raw)
            } else if line == "[global]" || line == "[www]" {
                section = line;
                rendered.push_str(raw);
                if line == "[www]" {
                    rendered
                        .push_str("\nping.path = /flyenv-fpm-ping\nping.response = flyenv-ready")
                }
            } else {
                let invalid =
                    || Error::new("config", "Unsupported PHP-FPM pool setting or managed path");
                let (name, value) = line.split_once('=').ok_or_else(invalid)?;
                let name = name.trim();
                let value = value.trim();
                let allowed = match (section, name) {
                    ("[global]", "pid") => value == "run/php-fpm.pid",
                    ("[global]", "error_log") => value == "log/php-fpm.log",
                    ("[global]", "log_level") => {
                        ["alert", "error", "warning", "notice", "debug"].contains(&value)
                    }
                    ("[www]", "listen") if !listen && value == "run/php-fpm.sock" => {
                        listen = true;
                        rendered.push_str(&format!("listen = {}\n", self.socket.display()));
                        continue;
                    }
                    ("[www]", "listen.allowed_clients") => value == "127.0.0.1",
                    ("[www]", "slowlog") => value == "log/php-fpm-slow.log",
                    ("[www]", "pm") => ["dynamic", "static", "ondemand"].contains(&value),
                    (
                        "[www]",
                        "pm.max_children"
                        | "pm.start_servers"
                        | "pm.min_spare_servers"
                        | "pm.max_spare_servers"
                        | "pm.max_requests"
                        | "request_slowlog_timeout"
                        | "pm.process_idle_timeout",
                    ) => value.parse::<u32>().is_ok(),
                    _ => false,
                };
                if !allowed {
                    return Err(invalid());
                }
                rendered.push_str(raw)
            }
            rendered.push('\n');
        }
        if !listen {
            return Err(Error::new(
                "config",
                "The managed PHP-FPM socket is required",
            ));
        }
        Ok(rendered)
    }
}
impl PhpModule {
    /// Original macOS template. Keep any existing user replacement and never
    /// install a root into the system trust store.
    pub(super) fn init_ca_cert(&self) -> Result<PathBuf> {
        let _guard = lock(&self.files)?;
        let folder = self.owner.create_subdirectory(Path::new("CA"))?;
        let file = folder.join("cacert.pem");
        if !file.try_exists()? {
            let mut temp = tempfile::NamedTempFile::new_in(&folder)?;
            temp.write_all(include_bytes!("cacert.pem"))?;
            temp.as_file().sync_all()?;
            if let Err(error) = temp.persist_noclobber(&file)
                && error.error.kind() != std::io::ErrorKind::AlreadyExists
            {
                return Err(error.error.into());
            }
        }
        files::checked_private_file(&file, &self.owner.path)
    }

    pub(super) fn paths(&self, bin: &Path) -> Result<Paths> {
        let installed = lock(&self.verified)?
            .get(bin)
            .cloned()
            .ok_or_else(|| Error::new("selection", "Select a scanned PHP-FPM installation"))?;
        if self.owner.path.canonicalize()? != self.owner.path
            || bin.canonicalize()? != bin
            || Fingerprint::read(bin)? != installed.fingerprint
        {
            return Err(Error::new(
                "selection",
                "The PHP-FPM installation changed. Refresh the installation list.",
            ));
        }
        #[cfg(target_os = "macos")]
        {
            let packages = self.owner.path.join("packages");
            if bin.starts_with(&packages) && !releases::published(&packages, &installed.prefix) {
                return Err(Error::new(
                    "selection",
                    "PHP package changed. Refresh the installation list.",
                ));
            }
        }
        let hash = format!("{:x}", Sha256::digest(bin.as_os_str().as_encoded_bytes()));
        let series = installed
            .version
            .split('.')
            .take(2)
            .collect::<Vec<_>>()
            .join(".");
        let short = &hash[..16];
        let dir = self.owner.path.join(format!("php-{short}"));
        let sock = self.sockets.path().join(format!("{short}.sock"));
        Ok(Paths {
            bin: bin.into(),
            ini: dir.join("php.ini"),
            fpm: dir.join("conf/php-fpm.conf"),
            log: dir.join("var/log/php-fpm.log"),
            socket: sock,
            id: format!("{short}-{}", installed.version),
            dir,
            series,
            cli: discovery::cli(&installed, bin),
        })
    }
    pub(super) fn prepare(&self, doc: &Paths) -> Result<()> {
        let relative = doc
            .dir
            .strip_prefix(&self.owner.path)
            .map_err(|e| Error::new("ownership", e))?;
        for sub in ["conf", "var/log", "var/run", "ini-scan"] {
            self.owner.create_subdirectory(&relative.join(sub))?;
        }
        for (path, kind) in [(&doc.ini, Document::Ini), (&doc.fpm, Document::Fpm)] {
            if path.symlink_metadata().is_ok() {
                files::checked_private_file(path, &self.owner.path)?;
                continue;
            }
            let text = if kind == Document::Ini {
                doc.seed_ini()?
            } else {
                include_str!("php-fpm.conf").into()
            };
            let mut stage = tempfile::NamedTempFile::new_in(
                path.parent()
                    .ok_or_else(|| Error::new("ownership", "Invalid PHP config path"))?,
            )?;
            stage.write_all(text.as_bytes())?;
            stage.persist_noclobber(path).map_err(|e| e.error)?;
        }
        for path in [&doc.log, &doc.dir.join("var/log/php-fpm-slow.log")] {
            if path.symlink_metadata().is_ok() {
                files::checked_private_file(path, &self.owner.path)?;
            }
        }
        Ok(())
    }
    fn selected(&self) -> Result<Paths> {
        self.paths(Path::new(&self.get_preferences()?.selected))
    }
    fn resolve(&self, key: &str) -> Result<Paths> {
        if key.is_empty() {
            return self.selected();
        }
        let mut parts = key.split(':');
        let (Some("php"), Some(id), Some(_), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(Error::new("superseded", "Invalid PHP document identity"));
        };
        let bin = lock(&self.verified)?
            .iter()
            .find_map(|(bin, install)| {
                let hash = format!("{:x}", Sha256::digest(bin.as_os_str().as_encoded_bytes()));
                (id == format!("{}-{}", &hash[..16], install.version)).then(|| bin.clone())
            })
            .ok_or_else(|| {
                Error::new(
                    "superseded",
                    "The PHP document installation is no longer verified",
                )
            })?;
        self.paths(&bin)
    }
    fn log_path(&self, kind: &str) -> Result<PathBuf> {
        let p = self.resolve(kind)?;
        self.prepare(&p)?;
        if kind == p.kind("log") {
            return Ok(p.log);
        }
        let logs = p.dir.join("var/log");
        if kind == p.kind("slow") {
            return Ok(logs.join("php-fpm-slow.log"));
        }
        if kind != p.kind("error") {
            return Err(Error::new("superseded", "The PHP log selection changed"));
        }
        let file = files::read_config(&p.ini, &self.owner.path)?;
        let Some(raw) = ini::directive(&file.text, "error_log").filter(|s| !s.is_empty()) else {
            return Ok(PathBuf::new());
        };
        let path = Path::new(raw);
        let path = if path.is_absolute() {
            path.to_owned()
        } else {
            p.dir.join("var").join(path)
        };
        if path.parent() != Some(&logs) || path.extension().is_none_or(|ext| ext != "log") {
            return Err(Error::new(
                "outsideRoot",
                "PHP error_log must refer to this installation's private var/log directory",
            ));
        }
        Ok(path)
    }
}
fn revision(key: &str, file: &ConfigFile) -> Result<String> {
    Ok(format!(
        "{key}|{}|{}",
        files::file_id(&file.path.metadata()?)?,
        file.revision
    ))
}
// Project bindings are serialized tuple keys, including the first line of
// their revisions. Pool documents use php:<id>:<kind> or the default key.
// Delegate validation to the owner before acquiring any pool document lock.
impl ConfigProvider for PhpModule {
    fn read(&self) -> Result<ConfigFile> {
        self.read_target("")
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        #[cfg(target_os = "macos")]
        if target.starts_with('[') {
            return self.projects.read_target(target);
        }
        let _guard = lock(&self.files)?;
        let p = self.resolve(target)?;
        let doc = p.document_for(target)?;
        self.prepare(&p)?;
        let mut file = files::read_config(p.file(doc), &self.owner.path)?;
        file.revision = revision(&p.target(doc).kind, &file)?;
        Ok(file)
    }
    fn default_text(&self) -> Result<Option<String>> {
        self.default_for_target("")
    }
    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        #[cfg(target_os = "macos")]
        if target.starts_with('[') {
            return self.projects.default_for_target(target);
        }
        let _guard = lock(&self.files)?;
        let p = self.resolve(target)?;
        Ok(Some(
            match p.document_for(target)? {
                Document::Ini => include_str!("php.ini"),
                Document::Fpm => include_str!("php-fpm.conf"),
            }
            .into(),
        ))
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        #[cfg(target_os = "macos")]
        if revision.starts_with('[') {
            return self.projects.save(text, revision);
        }
        let _guard = lock(&self.files)?;
        let (target, _) = revision
            .split_once('|')
            .ok_or_else(|| Error::new("conflict", "Missing PHP document identity"))?;
        if target.is_empty() {
            return Err(Error::new("conflict", "Missing PHP document identity"));
        }
        let p = self.resolve(target)?;
        let doc = p.document_for(target)?;
        self.prepare(&p)?;
        let current = files::read_config(p.file(doc), &self.owner.path)?;
        if self::revision(target, &current)? != revision {
            return Err(Error::new(
                "conflict",
                "The PHP document changed. Reload before saving.",
            ));
        }
        if doc == Document::Fpm {
            p.checked_pool(text)?;
        }
        let mut result =
            files::save_config(p.file(doc), &self.owner.path, text, &current.revision)?;
        result.revision = self::revision(target, &result)?;
        Ok(result)
    }
}
impl LogProvider for PhpModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        #[cfg(target_os = "macos")]
        if kind.starts_with('[') {
            return self.projects.read_log(kind, cursor);
        }
        let _guard = lock(&self.files)?;
        let path = self.log_path(kind)?;
        if path.as_os_str().is_empty() {
            return Ok(LogChunk {
                path,
                text: String::new(),
                exists: false,
                reset: true,
                cursor: None,
            });
        }
        files::read_log(&path, &self.owner.path, kind, cursor)
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        #[cfg(target_os = "macos")]
        if kind.starts_with('[') {
            return self.projects.clear(kind);
        }
        let _guard = lock(&self.files)?;
        if !kind.ends_with(":log") {
            return Err(Error::new(
                "conflict",
                "Refresh the selected PHP log before clearing",
            ));
        }
        files::clear_log(&self.log_path(kind)?, &self.owner.path, kind)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        #[cfg(target_os = "macos")]
        if kind.starts_with('[') {
            return self.projects.clear_confirmed(kind, id);
        }
        let _guard = lock(&self.files)?;
        let path = self.log_path(kind)?;
        if path.as_os_str().is_empty() {
            return Err(Error::new("missing", "No PHP error log configured"));
        }
        files::clear_module_log(&path, &self.owner.path, kind, Some(id))
    }
}
