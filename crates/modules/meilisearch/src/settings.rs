use flyenv_shared::{Error, Result};
use std::{
    fs,
    os::unix::fs::MetadataExt,
    path::{Component, Path},
};
use toml_edit::{DocumentMut, value};

pub(super) const DEFAULT: &str = include_str!("meilisearch.toml");
pub(super) const MASK: &str = "<keep-existing-master-key>";

pub(super) struct Settings {
    pub port: u16,
    pub key: Option<String>,
    pub db: String,
    pub dumps: String,
    pub snapshots: String,
}

fn invalid() -> Error {
    Error::new(
        "config",
        "Invalid Meilisearch TOML or unsupported setting. Use local HTTP and managed relative data paths. TLS files, imports and automatic upgrades require a separate migration.",
    )
}

pub(super) fn document(text: &str) -> Result<DocumentMut> {
    text.parse().map_err(|_| invalid())
}

pub(super) fn key(doc: &DocumentMut) -> Result<Option<&str>> {
    doc.get("master_key")
        .map(|item| item.as_str().ok_or_else(invalid))
        .transpose()
}

pub(super) fn masked(text: &str) -> Result<String> {
    let mut doc = document(text)?;
    let secret = key(&doc)?.map(str::to_owned);
    if secret.is_some() {
        doc["master_key"] = value(MASK);
    }
    let mut masked = doc.to_string();
    if let Some(secret) = secret.filter(|s| !s.is_empty()) {
        masked = masked
            .split(MASK)
            .map(|part| part.replace(&secret, MASK))
            .collect::<Vec<_>>()
            .join(MASK);
    }
    Ok(masked
        .lines()
        .map(|line| {
            if line
                .trim_start()
                .strip_prefix('#')
                .is_some_and(|s| s.trim_start().starts_with("master_key") && s.contains('='))
                && line.trim() != "# master_key = \"YOUR_MASTER_KEY_VALUE\""
            {
                "# master_key is not set"
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + if masked.ends_with('\n') { "\n" } else { "" })
}

fn relative_path(raw: &str) -> Result<String> {
    let path = Path::new(raw);
    if raw.chars().any(char::is_control)
        || !path.components().any(|c| matches!(c, Component::Normal(_)))
        || path
            .components()
            .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
    {
        return Err(Error::new(
            "config",
            "Meilisearch paths must be relative to this version's working directory",
        ));
    }
    Ok(raw.into())
}

impl Settings {
    pub fn parse(doc: &DocumentMut) -> Result<Self> {
        let string = |name: &str, default: &str| -> Result<String> {
            Ok(doc
                .get(name)
                .map(|v| v.as_str().ok_or_else(invalid))
                .transpose()?
                .unwrap_or(default)
                .into())
        };
        for (name, item) in doc.iter() {
            let allowed = match name {
                "master_key"
                | "env"
                | "http_addr"
                | "db_path"
                | "dump_dir"
                | "snapshot_dir"
                | "http_payload_size_limit"
                | "log_level"
                | "max_indexing_memory" => item.is_str(),
                "max_indexing_threads" => item.as_integer().is_some_and(|n| n > 0),
                "no_analytics"
                | "ignore_missing_dump"
                | "ignore_dump_if_db_exists"
                | "ignore_missing_snapshot"
                | "ignore_snapshot_if_db_exists"
                | "ssl_require_auth"
                | "ssl_resumption"
                | "ssl_tickets"
                | "experimental_enable_metrics"
                | "experimental_reduce_indexing_memory_usage" => item.is_bool(),
                "schedule_snapshot" => item.is_bool() || item.as_integer().is_some_and(|n| n > 0),
                _ => false,
            };
            if !allowed {
                return Err(invalid());
            }
        }
        if doc.get("no_analytics").and_then(|v| v.as_bool()) == Some(false) {
            return Err(Error::new(
                "config",
                "The managed local service requires analytics to be disabled",
            ));
        }
        if ["ssl_require_auth", "ssl_resumption", "ssl_tickets"]
            .iter()
            .any(|name| doc.get(name).and_then(|v| v.as_bool()) == Some(true))
        {
            return Err(Error::new(
                "config",
                "This managed listener supports local HTTP. TLS settings require a separate configuration.",
            ));
        }
        let address = string("http_addr", "localhost:7700")?;
        let (host, port) = address.rsplit_once(':').ok_or_else(invalid)?;
        let port = port
            .parse::<u16>()
            .ok()
            .filter(|port| *port > 0)
            .ok_or_else(invalid)?;
        if !matches!(host, "localhost" | "127.0.0.1") {
            return Err(Error::new(
                "config",
                "Select an IPv4 loopback HTTP listener",
            ));
        }
        let mode = string("env", "development")?;
        let key = key(doc)?.map(str::to_owned);
        if !matches!(mode.as_str(), "development" | "production")
            || key.as_ref().is_some_and(|s| {
                s.is_empty()
                    || s == MASK
                    || s.len() > 4096
                    || !s.bytes().all(|c| c.is_ascii_graphic())
            })
        {
            return Err(invalid());
        }
        if mode == "production" && key.as_ref().is_none_or(|s| s.len() < 16) {
            return Err(Error::new(
                "config",
                "Production mode requires a master key of at least 16 characters",
            ));
        }
        let db = relative_path(&string("db_path", "./data.ms")?)?;
        let dumps = relative_path(&string("dump_dir", "dumps/")?)?;
        let snapshots = relative_path(&string("snapshot_dir", "snapshots/")?)?;
        let roots = [&db, &dumps, &snapshots].map(|path| {
            Path::new(path)
                .components()
                .filter_map(|part| match part {
                    Component::Normal(name) => Some(name),
                    _ => None,
                })
                .collect::<std::path::PathBuf>()
        });
        for (i, root) in roots.iter().enumerate() {
            if roots[i + 1..]
                .iter()
                .any(|other| root.starts_with(other) || other.starts_with(root))
            {
                return Err(Error::new(
                    "config",
                    "Choose separate database, dump and snapshot directories",
                ));
            }
        }
        Ok(Self {
            port,
            key,
            db,
            dumps,
            snapshots,
        })
    }
    pub fn check_paths(&self, cwd: &Path, version: &str) -> Result<()> {
        for name in [&self.db, &self.dumps, &self.snapshots] {
            let mut path = cwd.to_owned();
            for component in Path::new(name).components() {
                if let Component::Normal(segment) = component {
                    path.push(segment);
                    if path.is_symlink() || (path.try_exists()? && !path.is_dir()) {
                        return Err(Error::new(
                            "ownership",
                            "Meilisearch data directory identity changed",
                        ));
                    }
                }
            }
            if path.is_dir() {
                verify_tree(&path)?;
            }
        }
        let db = cwd.join(&self.db);
        if db.is_dir() && fs::read_dir(&db)?.next().is_some() {
            let stamp = db.join("VERSION");
            if !stamp.is_file()
                || stamp.metadata()?.len() > 128
                || fs::read_to_string(&stamp)?.trim() != version
            {
                return Err(Error::new(
                    "dataVersion",
                    "Existing database requires its original Meilisearch version or an explicit migration",
                ));
            }
        }
        Ok(())
    }
}

fn verify_tree(root: &Path) -> Result<()> {
    let mut dirs = vec![root.to_owned()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let metadata = fs::symlink_metadata(entry.path())?;
            if metadata.is_dir() {
                dirs.push(entry.path());
            } else if !metadata.is_file() || metadata.nlink() != 1 {
                return Err(Error::new(
                    "ownership",
                    "Unexpected link or special entry in Meilisearch data",
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_disjoint_private_and_databases_are_never_upgraded_implicitly() {
        for invalid in [
            "db_path = '/tmp/data.ms'",
            "snapshot_dir = '../outside'",
            "dump_dir = 'data.ms/dumps'",
            "ssl_require_auth = true",
            "http_addr = '0.0.0.0:7700'",
            "import_dump = 'old.dump'",
        ] {
            assert!(Settings::parse(&document(invalid).unwrap()).is_err());
        }
        let settings = Settings::parse(&document(DEFAULT).unwrap()).unwrap();
        let root = tempfile::tempdir().unwrap();
        let db = root.path().join("data.ms");
        fs::create_dir(&db).unwrap();
        fs::write(db.join("VERSION"), "1.24.0").unwrap();
        assert_eq!(
            settings
                .check_paths(root.path(), "1.51.0")
                .unwrap_err()
                .code,
            "dataVersion"
        );
        let other = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(other.path(), db.join("alias")).unwrap();
        assert_eq!(
            settings
                .check_paths(root.path(), "1.24.0")
                .unwrap_err()
                .code,
            "ownership"
        );
    }

    #[test]
    fn saved_secret_does_not_escape_through_comments_or_damage_the_keep_marker() {
        let text = "master_key = 'keep'\n# keep\n# master_key = 'YOUR_MASTER_KEY_VALUE-secret'\n";
        let result = masked(text).unwrap();
        assert_eq!(key(&document(&result).unwrap()).unwrap(), Some(MASK));
        assert!(!result.contains("-secret"));
        assert!(result.contains(&format!("# {MASK}\n")));
    }
}
