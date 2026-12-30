use flyenv_shared::{Error, Result};
use std::{
    fs,
    os::unix::fs::MetadataExt,
    path::{Component, Path},
};
use toml_edit::DocumentMut;

pub(super) const DEFAULT: &str = include_str!("meilisearch.toml");
pub(super) const MASK: &str = "<keep-existing-master-key>";

pub(super) struct Settings {
    pub port: u16,
    pub key: Option<String>,
    pub db: String,
    pub dumps: String,
    pub snapshots: String,
    pub tls: bool,
    inputs: Vec<(String, bool)>,
}

pub(super) fn invalid() -> Error {
    Error::new(
        "config",
        "Invalid Meilisearch TOML or unsupported setting. Use a local listener and separate working directories.",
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
    Ok(super::redaction::Projection::new(text)?.text)
}

fn relative_path(raw: &str, cwd: Option<&Path>) -> Result<String> {
    // The native chooser returns an absolute path. It is valid only inside
    // the selected bin's authorized working directory.
    let origin = Path::new(raw);
    let path = cwd
        .and_then(|dir| origin.strip_prefix(dir).ok())
        .unwrap_or(origin);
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
    Ok(path.to_str().ok_or_else(invalid)?.into())
}

impl Settings {
    pub fn parse_in(doc: &DocumentMut, cwd: Option<&Path>) -> Result<Self> {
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
                "log_level" => item.as_str().is_some_and(|value| {
                    ["OFF", "ERROR", "WARN", "INFO", "DEBUG", "TRACE"].contains(&value)
                }),
                "http_payload_size_limit" | "max_indexing_memory" => item
                    .as_str()
                    .is_some_and(|s| s.parse::<byte_unit::Byte>().is_ok()),
                "master_key" | "env" | "http_addr" | "db_path" | "dump_dir" | "snapshot_dir"
                | "ssl_cert_path" | "ssl_key_path" | "ssl_auth_path" | "ssl_ocsp_path"
                | "import_snapshot" | "import_dump" => item.is_str(),
                "max_indexing_threads" | "experimental_max_number_of_batched_tasks" => {
                    item.as_integer().is_some_and(|n| n > 0)
                }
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
                return Err(match name {
                    "log_level" => Error::new(
                        "config",
                        "Use OFF, ERROR, WARN, INFO, DEBUG or TRACE for log_level",
                    ),
                    "http_payload_size_limit" | "max_indexing_memory" => Error::new(
                        "config",
                        "Provide a quoted byte size, for example 100 MB or 2 GiB",
                    ),
                    _ => invalid(),
                });
            }
        }
        let enabled = |key: &str| doc.get(key).and_then(|value| value.as_bool()) == Some(true);
        let path = |key: &str| -> Result<Option<String>> {
            doc.get(key)
                .map(|value| {
                    value
                        .as_str()
                        .filter(|s| !s.is_empty() && !s.chars().any(char::is_control))
                        .map(str::to_owned)
                        .ok_or_else(invalid)
                })
                .transpose()
        };
        let certificate = path("ssl_cert_path")?;
        let client_auth = enabled("ssl_require_auth");
        let mut inputs = Vec::new();
        for key in [
            "ssl_key_path",
            "ssl_cert_path",
            "ssl_auth_path",
            "ssl_ocsp_path",
        ] {
            if let Some(file) = path(key)? {
                inputs.push((file, false));
            }
        }
        if certificate.is_some() != doc.contains_key("ssl_key_path")
            || client_auth && (!doc.contains_key("ssl_auth_path") || certificate.is_none())
        {
            return Err(Error::new(
                "config",
                "Provide the server certificate and key together, and a trust file for required client authentication",
            ));
        }
        if doc.contains_key("import_dump") && doc.contains_key("import_snapshot") {
            return Err(Error::new(
                "config",
                "Select one Meilisearch dump or snapshot to import",
            ));
        }
        for kind in ["dump", "snapshot"] {
            if let Some(file) = path(&format!("import_{kind}"))? {
                inputs.push((file, enabled(&format!("ignore_missing_{kind}"))));
            }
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
        let db = relative_path(&string("db_path", "./data.ms")?, cwd)?;
        let dumps = relative_path(&string("dump_dir", "dumps/")?, cwd)?;
        let snapshots = relative_path(&string("snapshot_dir", "snapshots/")?, cwd)?;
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
            tls: certificate.is_some(),
            inputs,
        })
    }
    pub fn check_paths(&self, cwd: &Path, version: &str) -> Result<()> {
        for (input, optional) in &self.inputs {
            let path = cwd.join(input);
            if *optional && !path.is_symlink() && !path.try_exists()? {
                continue;
            }
            let metadata = path.symlink_metadata()?;
            if !metadata.is_file() || path.canonicalize()? != path || metadata.nlink() != 1 {
                return Err(Error::new(
                    "ownership",
                    "Select a regular Meilisearch import or TLS file",
                ));
            }
        }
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
            "import_dump = 'old.dump'\nimport_snapshot = 'old.snapshot'",
        ] {
            assert!(Settings::parse_in(&document(invalid).unwrap(), None).is_err());
        }
        let settings = Settings::parse_in(&document(DEFAULT).unwrap(), None).unwrap();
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
        assert!(result.contains("# [private Meilisearch comment"));
        assert_eq!(
            super::super::redaction::Projection::new(text)
                .unwrap()
                .restore(&result)
                .unwrap(),
            text
        );
    }
}

#[test]
fn common_options_imports_and_local_certificates_are_preserved() {
    let workspace = tempfile::tempdir().unwrap();
    let base = workspace.path().canonicalize().unwrap();
    for name in ["dump", "cert", "key", "ca", "ocsp"] {
        fs::write(base.join(name), b"private input").unwrap();
    }
    let doc = document(&format!(
        r#"
db_path = "{}/indexes"
dump_dir = "./dumps"
snapshot_dir = "./snapshots"
http_addr = "127.0.0.1:7700"
master_key = "preserve=internal#characters"
env = "production"
log_level = "INFO"
no_analytics = false
max_indexing_threads = 4
max_indexing_memory = "2 GiB"
http_payload_size_limit = "100 MB"
ssl_require_auth = true
ssl_resumption = true
ssl_tickets = true
ssl_cert_path = "cert"
ssl_key_path = "key"
ssl_auth_path = "ca"
ssl_ocsp_path = "ocsp"
experimental_max_number_of_batched_tasks = 100
experimental_reduce_indexing_memory_usage = false
experimental_enable_metrics = true
import_dump = "dump"
ignore_missing_dump = false
ignore_dump_if_db_exists = true
schedule_snapshot = false
ignore_missing_snapshot = false
ignore_snapshot_if_db_exists = true
"#,
        base.display()
    ))
    .unwrap();
    let input = Settings::parse_in(&doc, Some(&base)).unwrap();
    assert!(input.tls);
    input.check_paths(&base, "1.24.0").unwrap();
    assert!(Settings::parse_in(&doc, Some(&base.join("other"))).is_err());
    let mut snapshot = doc.clone();
    snapshot.remove("import_dump");
    snapshot["import_snapshot"] = toml_edit::value("migration.snapshot");
    let settings = Settings::parse_in(&snapshot, Some(&base)).unwrap();
    assert!(settings.check_paths(&base, "1.24.0").is_err());
    snapshot["ignore_missing_snapshot"] = toml_edit::value(true);
    Settings::parse_in(&snapshot, Some(&base))
        .unwrap()
        .check_paths(&base, "1.24.0")
        .unwrap();
    std::os::unix::fs::symlink(&base, base.join("link")).unwrap();
    snapshot["ssl_key_path"] = toml_edit::value("link/key");
    assert!(
        Settings::parse_in(&snapshot, Some(&base))
            .unwrap()
            .check_paths(&base, "1.24.0")
            .is_err()
    );
}
