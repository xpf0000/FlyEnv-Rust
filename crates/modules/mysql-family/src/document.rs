use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use flyenv_shared::Error;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{io::Write, os::unix::fs::MetadataExt};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Target {
    pub series: String,
    pub kind: String,
    pub socket: PathBuf,
    pub error_kind: String,
    pub slow_kind: String,
}
pub(super) struct Documents {
    family: Family,
    pub bin: PathBuf,
    pub prefix: PathBuf,
    pub client: PathBuf,
    pub initializer: Option<PathBuf>,
    pub version: String,
    pub target: Target,
    pub data: PathBuf,
    pub config: PathBuf,
    pub error: PathBuf,
    pub slow: PathBuf,
}
// MySQL option files accept quoted strings with backslash escapes.
fn option_path(path: &Path) -> Result<String> {
    let text = path
        .to_str()
        .filter(|s| !s.chars().any(char::is_control))
        .ok_or_else(|| Error::new("path", "Unsupported SQL configuration path"))?;
    Ok(format!(
        "\"{}\"",
        text.replace('\\', "\\\\").replace('"', "\\\"")
    ))
}
impl Documents {
    pub(super) fn require_managed(&self, root: &Path) -> Result<()> {
        if self.data.parent() != Some(root) || self.config.parent() != Some(root) {
            return Err(Error::new(
                "ownership",
                "The existing SQL server has no verified Native data ownership and health account. Its configuration and data were preserved.",
            ));
        }
        Ok(())
    }
    fn default_text(&self) -> Result<String> {
        Ok(format!(
            "[{}]\n# Only allow connections from localhost\nbind-address = 127.0.0.1\nsql-mode=NO_ENGINE_SUBSTITUTION\n{}datadir={}\n",
            self.family.server(),
            if self.family == Family::Mysql {
                String::new()
            } else {
                String::from("port = 3306\nsocket=\"/tmp/mysql.sock\"\n")
            },
            option_path(&self.data)?
        ))
    }
    fn token(&self, target: Option<&str>) -> Result<()> {
        if target.is_some_and(|id| id != self.target.kind) {
            return Err(Error::new("superseded", "SQL configuration target changed"));
        }
        Ok(())
    }
    pub fn endpoint(&self, text: &str) -> Result<(u16, PathBuf)> {
        let mut address = None;
        let mut port = 3306;
        let mut section = false;
        for (idx, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            if line == "[mysqld]" || (self.family == Family::Mariadb && line == "[mariadbd]") {
                section = true;
                continue;
            }
            let bad = || {
                Error::new(
                    "config",
                    format!(
                        "Invalid or unsupported private SQL setting on line {}",
                        idx + 1
                    ),
                )
            };
            let (key, value) = line.split_once('=').ok_or_else(bad)?;
            let v = value.trim();
            if !section {
                return Err(bad());
            }
            match key.trim().replace('_', "-").as_str() {
                "port" => port = v.parse::<u16>().ok().filter(|n| *n != 0).ok_or_else(bad)?,
                "bind-address" if v == "127.0.0.1" => (),
                "datadir" if v == option_path(&self.data)? || Some(v) == self.data.to_str() => (),
                "socket" => {
                    let path = v
                        .strip_prefix('"')
                        .and_then(|s| s.strip_suffix('"'))
                        .or_else(|| v.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
                        .unwrap_or(v)
                        .trim();
                    let path = if path.is_empty() {
                        "/tmp/mysql.sock"
                    } else {
                        path
                    };
                    if address.is_some() || !socket::valid_path(path) {
                        return Err(Error::new(
                            "config",
                            "Expected one absolute SQL socket path (maximum 103 bytes)",
                        ));
                    }
                    address = Some(PathBuf::from(path));
                }
                "query-cache-size"
                    if self.family == Family::Mysql && !self.version.starts_with("5.") =>
                {
                    return Err(bad());
                }
                "sql-mode"
                    if !v.is_empty()
                        && v.bytes()
                            .all(|b| b.is_ascii_uppercase() || b == b'_' || b == b',') => {}
                "max-connections"
                | "max-connect-errors"
                | "long-query-time"
                | "thread-cache-size"
                | "table-open-cache"
                | "slow-query-log"
                | "innodb-buffer-pool-size"
                | "innodb-log-buffer-size"
                | "query-cache-size"
                | "key-buffer-size"
                | "sort-buffer-size"
                | "read-buffer-size"
                | "read-rnd-buffer-size"
                | "join-buffer-size"
                | "max-allowed-packet"
                | "tmp-table-size"
                | "max-heap-table-size" => {
                    let digits = v.trim_end_matches(['K', 'M', 'G', 'k', 'm', 'g']);
                    if digits.is_empty()
                        || !digits.bytes().all(|c| c.is_ascii_digit())
                        || v.len() - digits.len() > 1
                    {
                        return Err(bad());
                    }
                }
                _ => return Err(bad()),
            }
        }
        Ok((
            port,
            address.unwrap_or_else(|| PathBuf::from("/tmp/mysql.sock")),
        ))
    }
}
impl SqlModule {
    pub(super) fn selected(&self, expected: Option<&Path>) -> Result<Documents> {
        let selected = PathBuf::from(self.get_preferences()?.selected);
        if expected.is_some_and(|p| p != selected) {
            return Err(Error::new(
                "superseded",
                "SQL installation selection changed",
            ));
        }
        self.documents(&selected)
    }
    /// my-X.Y.cnf may name a custom datadir even if data-X.Y is missing.
    /// Neither file is evidence of our .flyenv-owned/health credentials.
    pub(super) fn series_paths(&self, series: &str) -> Result<(PathBuf, PathBuf)> {
        let root = &self.owner.path;
        let data = format!("data-{series}");
        let config = format!("my-{series}.cnf");
        let local = (root.join(&data), root.join(&config));
        if local.0.is_symlink()
            || local.0.try_exists()?
            || !root
                .parent()
                .is_some_and(flyenv_platform::paths::is_desktop_profile)
        {
            return Ok(local);
        }
        let old = flyenv_platform::paths::ServerPaths::current()?
            .server
            .join(self.family.name());
        flyenv_platform::paths::check_profile(&old)?;
        let old_data = old.join(&data);
        let old_config = old.join(&config);
        let selected = flyenv_core::user_config::server_config_path(root, &config)?;
        if !old_data.is_symlink()
            && !old_data.try_exists()?
            && !old_config.is_symlink()
            && !old_config.try_exists()?
            && selected == local.1
        {
            return Ok(local);
        }
        if local.1.is_symlink() || local.1.try_exists()? {
            return Err(Error::new(
                "ownership",
                "Conflicting SQL configurations for this series",
            ));
        }
        if old_data.is_symlink() || old_data.try_exists()? && !old_data.is_dir() {
            return Err(Error::new(
                "ownership",
                "The existing SQL data directory changed",
            ));
        }
        if selected != old_config {
            return Err(Error::new(
                "ownership",
                "The existing SQL data directory has no verified configuration",
            ));
        }
        Ok((old_data, selected))
    }

    pub(super) fn documents(&self, bin: &Path) -> Result<Documents> {
        if self.owner.path.canonicalize()? != self.owner.path {
            return Err(Error::new("ownership", "SQL module root changed"));
        }
        let verified = lock(&self.verified)?;
        let install = verified
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Choose a verified SQL server"))?;
        install.verify()?;
        let series = install
            .version
            .split('.')
            .take(2)
            .collect::<Vec<_>>()
            .join(".");
        let root = &self.owner.path;
        let mut digest = Sha256::new();
        digest.update(bin.as_os_str().as_encoded_bytes());
        digest.update([0]);
        digest.update(install.version.as_bytes());
        let identity = bin.metadata()?;
        digest.update(identity.dev().to_le_bytes());
        digest.update(identity.ino().to_le_bytes());
        digest.update(identity.ctime().to_le_bytes());
        digest.update(identity.ctime_nsec().to_le_bytes());
        let (data, config) = self.series_paths(&series)?;
        if config.parent() != Some(root) {
            digest.update(config.as_os_str().as_encoded_bytes());
        }
        let kind = format!("{}:{:x}", self.family.name(), digest.finalize());
        Ok(Documents {
            family: self.family,
            bin: bin.into(),
            prefix: install.prefix.clone(),
            client: install.client.clone(),
            initializer: install.initializer.clone(),
            version: install.version.clone(),
            data,
            config,
            error: root.join(format!("error-{series}.log")),
            slow: root.join(format!("slow-{series}.log")),
            target: Target {
                socket: self.endpoints.checked()?.join(format!("{series}.sock")),
                series,
                error_kind: format!("{kind}:error"),
                slow_kind: format!("{kind}:slow"),
                kind,
            },
        })
    }
    pub(super) fn config_file(&self, doc: &Documents) -> Result<ConfigFile> {
        if doc.config.parent() != Some(&self.owner.path) {
            return flyenv_core::user_config::read_server_config(
                &self.owner.path,
                &format!("my-{}.cnf", doc.target.series),
            );
        }
        if !doc.config.try_exists()? && !doc.config.is_symlink() {
            let mut file = tempfile::NamedTempFile::new_in(&self.owner.path)?;
            file.write_all(doc.default_text()?.as_bytes())?;
            file.persist_noclobber(&doc.config).map_err(|e| e.error)?;
        }
        files::checked_private_file(&doc.config, &self.owner.path)?;
        let mut file = files::read_config(&doc.config, &self.owner.path)?;
        if self.family == Family::Mysql {
            // Only migrate the exact old generated defaults. Keep the disk revision
            // for optimistic writes and never rewrite a file just by opening it.
            let legacy = format!("port = 3306\nsocket={}\n", option_path(&doc.target.socket)?);
            let default = doc.default_text()?;
            if file.text == default.replace("datadir=", &(legacy + "datadir=")) {
                file.text = default;
            }
        }
        Ok(file)
    }
    fn read_bound(&self, target: Option<&str>) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let doc = self.selected(None)?;
        doc.token(target)?;
        let mut file = self.config_file(&doc)?;
        file.revision = format!("{}:{}", doc.target.kind, file.revision);
        Ok(file)
    }
    fn log_path(&self, kind: &str) -> Result<PathBuf> {
        let doc = self.selected(None)?;
        if doc.target.error_kind == kind {
            Ok(doc.error)
        } else if doc.target.slow_kind == kind {
            Ok(doc.slow)
        } else {
            Err(Error::new("superseded", "SQL log target changed"))
        }
    }
    pub(super) fn checked_optional(&self, path: &Path) -> Result<()> {
        if path.try_exists()? || path.is_symlink() {
            files::checked_private_file(path, &self.owner.path)?;
        }
        Ok(())
    }
}
impl ConfigProvider for SqlModule {
    fn read(&self) -> Result<ConfigFile> {
        self.read_bound(None)
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        self.read_bound(Some(target))
    }
    fn default_text(&self) -> Result<Option<String>> {
        self.default_for_target("")
    }
    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        let _guard = lock(&self.files)?;
        let doc = self.selected(None)?;
        doc.token((!target.is_empty()).then_some(target))?;
        Ok(Some(doc.default_text()?))
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let doc = self.selected(None)?;
        let digest = revision
            .strip_prefix(&format!("{}:", doc.target.kind))
            .ok_or_else(|| Error::new("conflict", "SQL configuration target changed"))?;
        doc.require_managed(&self.owner.path)?;
        doc.endpoint(text)?;
        self.validate_native(&doc, text)?;
        let mut file = files::save_private_config(&doc.config, &self.owner.path, text, digest)?;
        file.revision = format!("{}:{}", doc.target.kind, file.revision);
        Ok(file)
    }
}
impl LogProvider for SqlModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::read_log(&self.log_path(kind)?, &self.owner.path, kind, cursor)
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::clear_log(&self.log_path(kind)?, &self.owner.path, kind)
    }
}
