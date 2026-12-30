use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use flyenv_shared::Error;
use md5::{Digest, Md5};
use std::io::Write;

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

pub(super) struct Settings {
    pub port: u16,
    pub level: String,
    pub common: String,
}
pub(super) fn parse(text: &str) -> Result<Settings> {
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
                    .filter(|n| *n >= if cfg!(target_os = "linux") { 1 } else { 1024 })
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
        level: level.unwrap_or("warn").to_owned(),
        common: common
            .into_iter()
            .map(|(key, value)| format!("{key} {value}\n"))
            .collect(),
    })
}

// The document is the complete distribution file. Only the private service
// projection goes to the supervised process. Never execute imported Includes.
fn projected(text: &str) -> impl Iterator<Item = (&str, bool)> {
    let mut depth = 0usize;
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(move |line| {
            let directive = line.split_ascii_whitespace().next().unwrap_or_default();
            let editable = depth == 0
                && ([
                    "Timeout",
                    "LogLevel",
                    "KeepAlive",
                    "KeepAliveTimeout",
                    "MaxKeepAliveRequests",
                    "LimitRequestBody",
                ]
                .iter()
                .any(|name| directive.eq_ignore_ascii_case(name))
                    || (directive.eq_ignore_ascii_case("Listen")
                        && line
                            .split_ascii_whitespace()
                            .nth(1)
                            .is_some_and(|a| a.starts_with("127.0.0.1:"))));
            if line.starts_with("</") {
                depth = depth.saturating_sub(1);
            } else if line.starts_with('<') {
                depth += 1;
            }
            (line, editable)
        })
}
fn fixed_directives(text: &str) -> Vec<&str> {
    projected(text)
        .filter_map(|(line, editable)| (!editable).then_some(line))
        .collect()
}
pub(super) fn runtime_settings(text: &str) -> Result<Settings> {
    if !text.lines().any(|line| {
        line.starts_with("IncludeOptional ") && line.ends_with("/vhost/apache/*.conf\"")
    }) {
        return parse(text);
    }
    let mut values = String::new();
    let mut private_listener = false;
    let mut timeout = None;
    for (line, editable) in projected(text) {
        if editable {
            // #resetConf prepends 120 even when the distribution sets a
            // later global Timeout. Apache uses the last such assignment.
            if line
                .split_ascii_whitespace()
                .next()
                .is_some_and(|name| name.eq_ignore_ascii_case("Timeout"))
            {
                timeout = Some(line);
                continue;
            }
            private_listener |= line
                .split_ascii_whitespace()
                .next()
                .is_some_and(|key| key.eq_ignore_ascii_case("Listen"));
            values.push_str(line);
            values.push('\n');
        }
    }
    if let Some(line) = timeout {
        values.push_str(line);
        values.push('\n');
    }
    if !private_listener {
        values.push_str("Listen 127.0.0.1:18089\n");
    }
    parse(&values)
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
        let key = format!(
            "{:032x}",
            u128::from_be_bytes(Md5::digest(bin.as_os_str().as_encoded_bytes()).into())
        );
        Ok(self
            .owner
            .path
            .join("common/conf")
            .join(format!("{key}.conf")))
    }
    pub(super) fn install_dir(&self, bin: &Path) -> Result<PathBuf> {
        let verified = lock(&self.verified)?;
        let install = verified
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a scanned Apache installation"))?;
        install.verify(bin)?;
        Ok(install.prefix.clone())
    }
    pub(super) fn config_path(&self, bin: &Path) -> Result<PathBuf> {
        let path = self.config_location(bin)?;
        if !path.try_exists()? && !path.is_symlink() {
            return Err(Error::new("missing", "No Apache configuration found"));
        }
        files::checked_private_file(&path, &self.owner.path)
    }
    fn bound(&self, expected: Option<&str>) -> Result<(String, PathBuf)> {
        let bin = self.selected()?;
        let key = format!("apache:{}", bin.display());
        if expected.is_some_and(|s| s != key) {
            return Err(Error::new("superseded", "Apache selection changed"));
        }
        Ok((key, self.config_location(&bin)?))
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
        let backup = path.with_extension("default.conf");
        if !backup.try_exists()? && !backup.is_symlink() {
            return Ok(None);
        }
        let private = files::checked_private_file(&backup, &self.owner.path)?;
        Ok(Some(files::read_config(&private, &self.owner.path)?.text))
    }
    fn read(&self) -> Result<ConfigFile> {
        self.read_target("")
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let (key, path) = self.bound((!target.is_empty()).then_some(target))?;
        if !path.try_exists()? && !path.is_symlink() {
            return Err(Error::new("missing", "No Apache configuration found"));
        }
        let mut doc = files::read_config(
            &files::checked_private_file(&path, &self.owner.path)?,
            &self.owner.path,
        )?;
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
        let settings = runtime_settings(text)?;
        let current = files::read_config(
            &files::checked_private_file(&path, &self.owner.path)?,
            &self.owner.path,
        )?;
        if current.revision != revision {
            return Err(Error::new("conflict", "Apache configuration changed"));
        }
        let fixed = fixed_directives(text);
        if !fixed.is_empty() && fixed != fixed_directives(&current.text) {
            let backup = files::checked_private_file(
                &path.with_extension("default.conf"),
                &self.owner.path,
            )?;
            if fixed != fixed_directives(&files::read_config(&backup, &self.owner.path)?.text) {
                return Err(Error::new(
                    "config",
                    "Unsupported change to Apache installation directives",
                ));
            }
        }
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
    fn a_distribution_timeout_after_the_flyenv_prefix_remains_effective() {
        let text = "Timeout 120\nTimeout 81\n<Directory />\nTimeout 50\n</Directory>\nIncludeOptional \"/data/vhost/apache/*.conf\"";
        assert_eq!(runtime_settings(text).unwrap().common, "Timeout 81\n");
    }

    #[test]
    fn private_settings_accept_only_one_supported_loopback_listener_and_an_apache_log_level() {
        #[cfg(target_os = "linux")]
        assert_eq!(parse("Listen 127.0.0.1:80").unwrap().port, 80);
        assert_eq!(parse("Listen 127.0.0.1:18089").unwrap().port, 18089);
        let edited = parse("# author\r\nlisten 127.0.0.1:49152\r\nLogLevel info\n").unwrap();
        assert_eq!((edited.port, edited.level.as_str()), (49152, "info"));
        for input in [
            "",
            "Listen 80",
            "Listen 127.0.0.1:0",
            #[cfg(not(target_os = "linux"))]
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
