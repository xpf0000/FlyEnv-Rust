//! Independent original stores in FlyEnv c39c72d. Keep stable settings
//! fields separate from the renderer's note keys and runtime state.
use flyenv_platform::version_cache::Fingerprint;
use flyenv_shared::{Error, Result};
use serde::Serialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    os::unix::fs::MetadataExt,
    path::{Component, Path, PathBuf},
};

// The pinned fork's macOS discovery consumers of setup.<typeFlag>.dirs.
const CUSTOM_DIRECTORIES: &[&str] = &[
    "apache",
    "bun",
    "caddy",
    "clickhouse",
    "cliproxyapi",
    "cloudflared",
    "composer",
    "consul",
    "deno",
    "dotnet",
    "elasticsearch",
    "erlang",
    "etcd",
    "flutter",
    "frankenphp",
    "golang",
    "gradle",
    "java",
    "mailpit",
    "mariadb",
    "maven",
    "meilisearch",
    "memcached",
    "minio",
    "mkcert",
    "mongodb",
    "mysql",
    "neo4j",
    "nginx",
    "node",
    "numa",
    "ollama",
    "opensearch",
    "perl",
    "php",
    "postgresql",
    "pure-ftpd",
    "python",
    "qdrant",
    "rabbitmq",
    "redis",
    "rnacos",
    "roadrunner",
    "ruby",
    "rust",
    "rustfs",
    "swoole-cli",
    "temporal",
    "temporal-cli",
    "tomcat",
    "typesense",
    "zig",
    "zincsearch",
];
const DIRECTORY_LIMIT: usize = 128;
const NOTE_LIMIT: usize = 5000;

#[derive(Clone, Serialize)]
pub(super) struct SavedInstallation {
    pub bin: PathBuf,
    pub path: PathBuf,
    pub version: String,
    #[serde(skip)]
    anchor: Option<(PathBuf, PathBuf, Fingerprint)>,
}

impl SavedInstallation {
    fn inspect(&self) -> Option<(PathBuf, PathBuf, Fingerprint)> {
        let root = self.path.canonicalize().ok()?;
        let bin = self.bin.canonicalize().ok()?;
        let stamp = Fingerprint::read(&bin).ok()?;
        (root.is_dir() && bin.starts_with(&root)).then_some((root, bin, stamp))
    }

    pub(super) fn still_available(&self) -> Option<(&Path, &Path)> {
        let anchor = self.anchor.as_ref()?;
        (self.inspect().as_ref() == Some(anchor))
            .then_some((anchor.0.as_path(), anchor.1.as_path()))
    }
}

pub(super) struct SavedDirectory {
    pub path: PathBuf,
    anchor: Option<(PathBuf, u64, u64)>,
}

impl SavedDirectory {
    pub(super) fn inspect(path: &Path) -> Option<(PathBuf, u64, u64)> {
        let canonical = path.canonicalize().ok()?;
        let metadata = fs::metadata(&canonical).ok()?;
        (metadata.is_dir() && canonical.parent().is_some()).then_some((
            canonical,
            metadata.dev(),
            metadata.ino(),
        ))
    }

    pub(super) fn still_available(&self) -> Option<&Path> {
        let anchor = self.anchor.as_ref()?;
        (Self::inspect(&self.path).as_ref() == Some(anchor)).then_some(anchor.0.as_path())
    }
}

#[derive(Default)]
pub(super) struct RequestedModule {
    pub directories: Vec<SavedDirectory>,
    pub selection: Option<SavedInstallation>,
    pub notes: Vec<(SavedInstallation, String)>,
    pub invalid_entries: usize,
}

#[derive(Default)]
pub(super) struct Requested {
    pub modules: BTreeMap<String, RequestedModule>,
    pub unavailable: Vec<String>,
}

fn invalid() -> Error {
    Error::new(
        "legacyVersions",
        "Select a valid original FlyEnv preferences copy or version note export",
    )
}

fn document(raw: &str) -> Result<Value> {
    serde_json::from_str(raw).map_err(|_| invalid())
}

fn path(value: &Value) -> Option<PathBuf> {
    let text = value.as_str()?;
    if text.len() > 4096 || text.contains('\0') {
        return None;
    }
    let path = Path::new(text);
    (path.is_absolute()
        && path.parent().is_some()
        && path
            .components()
            .all(|part| matches!(part, Component::RootDir | Component::Normal(_))))
    .then(|| path.to_owned())
}

fn identity(bin: &Value, directory: &Value, version: &Value) -> Option<SavedInstallation> {
    let version = version.as_str()?;
    if version.is_empty() || version.len() > 256 || version.chars().any(char::is_control) {
        return None;
    }
    let mut installation = SavedInstallation {
        bin: path(bin)?,
        path: path(directory)?,
        version: version.into(),
        anchor: None,
    };
    installation.anchor = installation.inspect();
    Some(installation)
}

fn directories(source: &Value, record: &mut RequestedModule) {
    if let Some(items) = source.as_array() {
        let mut seen = BTreeSet::new();
        record.invalid_entries += items.len().saturating_sub(DIRECTORY_LIMIT);
        for candidate in items.iter().take(DIRECTORY_LIMIT) {
            if let Some(directory) = path(candidate) {
                if seen.insert(directory.clone()) {
                    record.directories.push(SavedDirectory {
                        anchor: SavedDirectory::inspect(&directory),
                        path: directory,
                    });
                }
            } else {
                record.invalid_entries += 1;
            }
        }
    } else {
        record.invalid_entries += 1;
    }
}

fn configuration(result: &mut Requested, raw: &str, supported: &BTreeSet<&str>) -> Result<()> {
    let data = document(raw)?;
    if !data["setup"].is_object() && !data["server"].is_object() {
        return Err(invalid());
    }
    let flags: BTreeSet<_> = ["setup", "server"]
        .into_iter()
        .filter_map(|name| data[name].as_object())
        .flat_map(|object| object.keys())
        .collect();
    for id in flags {
        let dirs = data["setup"][id]
            .get("dirs")
            .filter(|value| !value.as_array().is_some_and(Vec::is_empty));
        let current = data["server"][id].get("current").filter(|value| {
            !value.is_null() && !value.as_object().is_some_and(serde_json::Map::is_empty)
        });
        if dirs.is_none() && current.is_none() {
            continue;
        }
        if !crate::visibility::valid_id(id) {
            continue;
        }
        if !supported.contains(id.as_str()) {
            result.unavailable.push(id.clone());
            continue;
        }
        let record = result.modules.entry(id.clone()).or_default();
        if let Some(value) = dirs {
            if CUSTOM_DIRECTORIES.contains(&id.as_str()) {
                directories(value, record);
            } else {
                record.invalid_entries += 1;
            }
        }
        if let Some(value) = current {
            record.selection = identity(&value["bin"], &value["path"], &value["version"]);
            if record.selection.is_none() {
                record.invalid_entries += 1;
            }
        }
    }
    Ok(())
}

fn note_export(result: &mut Requested, raw: &str, supported: &BTreeSet<&str>) -> Result<()> {
    let data = document(raw)?;
    let notes = data["notes"].as_object().ok_or_else(invalid)?;
    if data["format"] != "flyenv-installed-version-notes"
        || data["version"] != 1
        || notes.len() > NOTE_LIMIT
    {
        return Err(invalid());
    }
    for (key, value) in notes {
        let key: Value = serde_json::from_str(key).map_err(|_| invalid())?;
        let tuple = key
            .as_array()
            .filter(|values| values.len() == 4)
            .ok_or_else(invalid)?;
        let id = tuple[0].as_str().ok_or_else(invalid)?;
        if !crate::visibility::valid_id(id) {
            continue;
        }
        if !supported.contains(id) {
            result.unavailable.push(id.into());
            continue;
        }
        let record = result.modules.entry(id.into()).or_default();
        let text = value.as_str().map(str::trim);
        if let (Some(saved), Some(text)) = (identity(&tuple[2], &tuple[3], &tuple[1]), text)
            && !text.is_empty()
            && !text.chars().any(char::is_control)
        {
            record.notes.push((saved, text.chars().take(200).collect()));
        } else {
            record.invalid_entries += 1;
        }
    }
    Ok(())
}

pub(super) fn parse(
    configuration_copy: Option<&str>,
    notes: Option<&str>,
    supported: &BTreeSet<&str>,
) -> Result<Requested> {
    let mut result = Requested::default();
    if let Some(raw) = configuration_copy {
        configuration(&mut result, raw, supported)?;
    }
    if let Some(raw) = notes {
        note_export(&mut result, raw, supported)?;
    }
    result.unavailable.sort();
    result.unavailable.dedup();
    Ok(result)
}
