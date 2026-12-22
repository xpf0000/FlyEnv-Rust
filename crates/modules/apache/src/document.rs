use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use flyenv_shared::Error;
use sha2::{Digest, Sha256};
use std::io::Write;

pub(super) const MANAGED: &str = "\n# FlyEnv managed server settings (read-only)\n";

pub(super) fn initialize(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| Error::new("path", path.display()))?;
    if path.try_exists()? || path.is_symlink() {
        files::checked_private_file(path, parent)?;
        return Ok(());
    }
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist_noclobber(path).map_err(|e| e.error)?;
    Ok(())
}

pub(super) struct Settings<'a> {
    pub port: u16,
    pub level: &'a str,
    pub common: String,
}
pub(super) fn parse(text: &str) -> Result<Settings<'_>> {
    let mut common = BTreeMap::new();
    let mut port = None;
    let mut level = None;
    if text.len() > 1024 * 1024 {
        return Err(Error::new("config", "Apache configuration exceeds 1 MiB"));
    }
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let invalid = || {
            Error::new(
                "config",
                format!(
                    "Invalid or duplicate Apache directive on line {}. Use a private loopback Listen, LogLevel or a Common setting.",
                    index + 1
                ),
            )
        };
        let mut fields = trimmed.split_ascii_whitespace();
        let directive = fields.next().unwrap_or_default();
        let arg = fields.next().ok_or_else(invalid)?;
        if fields.next().is_some() {
            return Err(invalid());
        }
        if directive.eq_ignore_ascii_case("listen") && port.is_none() {
            port = Some(
                arg.strip_prefix("127.0.0.1:")
                    .and_then(|n| n.parse::<u16>().ok())
                    .filter(|n| *n >= 1024)
                    .ok_or_else(invalid)?,
            );
        } else if directive.eq_ignore_ascii_case("loglevel")
            && level.is_none()
            && matches!(
                arg,
                "emerg" | "alert" | "crit" | "error" | "warn" | "notice" | "info" | "debug"
            )
        {
            level = Some(arg);
        } else if let Some(name) = [
            "Timeout",
            "KeepAlive",
            "KeepAliveTimeout",
            "MaxKeepAliveRequests",
            "LimitRequestBody",
        ]
        .into_iter()
        .find(|name| directive.eq_ignore_ascii_case(name))
        {
            let valid = if name == "KeepAlive" {
                arg.eq_ignore_ascii_case("on") || arg.eq_ignore_ascii_case("off")
            } else {
                arg.bytes().all(|c| c.is_ascii_digit()) && arg.parse::<i32>().is_ok()
            };
            if !valid || common.insert(name, arg).is_some() {
                return Err(invalid());
            }
        } else {
            return Err(invalid());
        }
    }
    Ok(Settings {
        port: port.ok_or_else(|| Error::new("config", "A private loopback Listen is required"))?,
        level: level.unwrap_or("warn"),
        common: common
            .into_iter()
            .map(|(key, value)| format!("{key} {value}\n"))
            .collect(),
    })
}

impl ApacheModule {
    pub(super) fn verified_bin(&self, bin: &Path) -> Result<()> {
        lock(&self.verified)?
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a scanned Apache installation"))?
            .verify(bin)
    }
    pub(super) fn selected(&self) -> Result<PathBuf> {
        let bin = PathBuf::from(self.get_preferences()?.selected);
        self.verified_bin(&bin)?;
        Ok(bin)
    }
    pub(super) fn config_location(&self, bin: &Path) -> Result<PathBuf> {
        self.verified_bin(bin)?;
        let key = format!("{:x}", Sha256::digest(bin.as_os_str().as_encoded_bytes()));
        Ok(self
            .owner
            .path
            .join("common/conf")
            .join(format!("{key}.conf")))
    }
    pub(super) fn config_path(&self, bin: &Path) -> Result<PathBuf> {
        let path = self.config_location(bin)?;
        self.owner.create_subdirectory(Path::new("common/conf"))?;
        if !path.try_exists()? && !path.is_symlink() {
            let text = self.read_default(bin, &path.with_extension("default.conf"))?;
            initialize(&path, text.as_bytes())?;
        }
        files::checked_private_file(&path, &self.owner.path)
    }
    fn read_default(&self, bin: &Path, path: &Path) -> Result<String> {
        if !path.try_exists()? && !path.is_symlink() {
            initialize(path, self.seed_template(bin)?.as_bytes())?;
        }
        let private = files::checked_private_file(path, &self.owner.path)?;
        let text = files::read_config(&private, &self.owner.path)?.text;
        self.settings(bin, &text)?;
        Ok(text)
    }
    pub(super) fn settings<'a>(&self, bin: &Path, text: &'a str) -> Result<Settings<'a>> {
        if text.contains(MANAGED) {
            let managed = self.managed_template(bin)?;
            return parse(text.strip_suffix(&managed).ok_or_else(|| {
                Error::new("config", "FlyEnv managed Apache settings cannot be changed")
            })?);
        }
        parse(text)
    }
    fn bound(&self, expected: Option<&str>) -> Result<(String, PathBuf)> {
        let bin = self.selected()?;
        let key = format!("apache:{}", bin.display());
        if expected.is_some_and(|s| s != key) {
            return Err(Error::new("superseded", "Apache selection changed"));
        }
        Ok((key, self.config_path(&bin)?))
    }
    pub(super) fn log_path(&self, kind: &str) -> Result<PathBuf> {
        let name = match kind {
            "access" => "access_log",
            "error" => "error_log",
            _ => return Err(Error::new("kind", "Unknown Apache log")),
        };
        let path = self
            .owner
            .create_subdirectory(Path::new("common/logs"))?
            .join(name);
        if path.is_symlink() || path.try_exists()? {
            files::checked_private_file(&path, &self.owner.path)?;
        }
        Ok(path)
    }
}

impl ConfigProvider for ApacheModule {
    fn default_text(&self) -> Result<Option<String>> {
        self.default_for_target("")
    }
    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        let _guard = lock(&self.files)?;
        let (_, path) = self.bound((!target.is_empty()).then_some(target))?;
        self.read_default(&self.selected()?, &path.with_extension("default.conf"))
            .map(Some)
    }
    fn read(&self) -> Result<ConfigFile> {
        self.read_target("")
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let (key, path) = self.bound((!target.is_empty()).then_some(target))?;
        let mut doc = files::read_config(&path, &self.owner.path)?;
        doc.revision = format!("{key}:{}", doc.revision);
        Ok(doc)
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let (key, path) = self.bound(None)?;
        let revision = revision
            .strip_prefix(&format!("{key}:"))
            .ok_or_else(|| Error::new("conflict", "Apache configuration selection changed"))?;
        let bin = self.selected()?;
        let settings = self.settings(&bin, text)?;
        let runtime = self.prepare(&bin, &settings)?;
        runtime.validate()?;
        let mut doc = files::save_private_config(&path, &self.owner.path, text, revision)?;
        doc.revision = format!("{key}:{}", doc.revision);
        Ok(doc)
    }
}
impl LogProvider for ApacheModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        files::read_log(&self.log_path(kind)?, &self.owner.path, kind, cursor)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        files::clear_module_log(&self.log_path(kind)?, &self.owner.path, kind, Some(id))
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        files::clear_log(&self.log_path(kind)?, &self.owner.path, kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_settings_accept_only_one_high_loopback_listener_and_an_apache_log_level() {
        assert_eq!(parse("Listen 127.0.0.1:18089").unwrap().port, 18089);
        let edited = parse("# author\r\nlisten 127.0.0.1:49152\r\nLogLevel info\n").unwrap();
        assert_eq!((edited.port, edited.level), (49152, "info"));
        for input in [
            "",
            "Listen 80",
            "Listen 127.0.0.1:1023",
            "Listen 0.0.0.0:8080",
            "Listen 127.0.0.1:65536",
            "Listen 127.0.0.1:2000\nListen 127.0.0.1:2001",
            "Listen 127.0.0.1:2000\nLogLevel unknown",
            "Include /outside.conf",
            "Listen 127.0.0.1:2000\nTimeout 1\ntimeout 2",
            "Listen 127.0.0.1:2000\nKeepAlive true",
            "Listen 127.0.0.1:2000\nLimitRequestBody -1",
            "Listen 127.0.0.1:2000\nKeepAliveTimeout 10000000000000",
            "Listen 127.0.0.1:2000\nTimeout 1\nInclude /outside.conf",
        ] {
            assert!(parse(input).is_err(), "{input}");
        }
    }
}
