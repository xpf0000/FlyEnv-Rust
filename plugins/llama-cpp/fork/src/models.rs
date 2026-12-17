//! Local model files and catalogue, ported from llama.cpp's models.ts,
//! localModel{Files,Identity}.ts and render/controller.ts at c39c72d.
mod paths;

use crate::gguf::{self, Description, Role};
use flyenv_platform::command::check_active;
use flyenv_shared::{Error, Result, lock, preferences};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, Metadata},
    io::{self, Read},
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::Mutex,
};

use paths::Entry;
pub(crate) use paths::{ModelStage, open_absolute_file};
pub use paths::{download_path, resolve_root, validate_custom_root};

const CATALOGUE: &str = "models.json";
const MAX_DEPTH: usize = 12;
const MAX_MODELS: usize = 5000;
const MAX_SIDECAR: u64 = 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalModel {
    pub repo_id: String,
    pub revision: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolved_revision: Option<String>,
    pub path: String,
    pub size: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    #[serde(default)]
    pub download_url: String,
    pub local_path: PathBuf,
    pub managed_root: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mtime_ms: Option<f64>,
    pub downloaded_at: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Description>,
    #[serde(default)]
    pub standalone: bool,
}

impl LocalModel {
    pub fn key(&self) -> String {
        model_key(&self.repo_id, &self.revision, &self.path)
    }
}

fn model_key(repo: &str, revision: &str, path: &str) -> String {
    serde_json::json!([repo, revision, path]).to_string()
}

fn local_repo_id(path: &Path) -> Result<String> {
    let path = path
        .to_str()
        .ok_or_else(|| invalid("The model path is not UTF-8"))?;
    let digest = format!("{:x}", Sha256::digest(path.as_bytes()));
    Ok(format!("local/{}", &digest[..20]))
}

#[derive(Default, Serialize)]
pub struct Scan {
    pub models: Vec<LocalModel>,
    pub skipped: Vec<String>,
}

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FileState {
    Available,
    Missing,
    Unverified,
}

fn invalid(message: impl ToString) -> Error {
    Error::new("model", message)
}

pub(crate) fn milliseconds(file: &Metadata) -> f64 {
    file.mtime() as f64 * 1000.0 + file.mtime_nsec() as f64 / 1_000_000.0
}

fn normalized_hash(hash: &str) -> Option<String> {
    let hash = hash.to_ascii_lowercase();
    let hash = hash.strip_prefix("sha256:").unwrap_or(&hash);
    (hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())).then(|| hash.to_owned())
}

fn revision_valid(value: &str) -> bool {
    !matches!(value, "" | "." | "..")
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
}

fn is_repo_id(value: &str) -> bool {
    value
        .split_once('/')
        .is_some_and(|(owner, repo)| revision_valid(owner) && revision_valid(repo))
}

fn is_gguf(path: &Path) -> bool {
    path.extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("gguf"))
}

fn is_model_name(value: &str) -> bool {
    is_gguf(Path::new(value))
        && value
            .split('/')
            .all(|part| !matches!(part, "" | "." | "..") && !part.contains(['\\', '\0']))
}

pub(crate) fn is_shard(path: &Path) -> bool {
    let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
        return false;
    };
    let suffix = stem.as_bytes();
    if suffix.len() < 15 {
        return false;
    }
    let suffix = &suffix[suffix.len() - 15..];
    suffix[0] == b'-'
        && suffix[6..10].eq_ignore_ascii_case(b"-of-")
        && suffix[1..6]
            .iter()
            .chain(&suffix[10..15])
            .all(u8::is_ascii_digit)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Sidecar {
    repo_id: String,
    revision: String,
    resolved_revision: Option<String>,
    path: String,
    local_path: PathBuf,
    size: Option<u64>,
    sha256: Option<String>,
    license: Option<String>,
    download_url: Option<String>,
    downloaded_at: Option<f64>,
}

fn sidecar_at(entry: &Entry, local_path: &Path, staged: bool) -> Result<Option<Sidecar>> {
    let file = match entry.open_sidecar() {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let mut bytes = Vec::new();
    file.take(MAX_SIDECAR + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_SIDECAR {
        return Err(invalid("Model sidecar is too large"));
    }
    let value: Sidecar = serde_json::from_slice(&bytes).map_err(invalid)?;
    if !is_repo_id(&value.repo_id)
        || !revision_valid(&value.revision)
        || !is_model_name(&value.path)
        || !value.local_path.is_absolute()
        || if staged {
            value.local_path != local_path
        } else {
            fs::canonicalize(&value.local_path).ok().as_deref() != Some(local_path)
        }
    {
        return Err(invalid("Sidecar identity does not match this model"));
    }
    Ok(Some(value))
}

fn sidecar(entry: &Entry, local_path: &Path) -> Result<Option<Sidecar>> {
    sidecar_at(entry, local_path, false)
}

pub(crate) fn imported_model(root: &Path, path: &Path, published: &Path) -> Result<LocalModel> {
    discover_as(root, path, published, &mut Vec::new())
}

fn discover(root: &Path, path: &Path, skipped: &mut Vec<String>) -> Result<LocalModel> {
    discover_as(root, path, root, skipped)
}

fn discover_as(
    root: &Path,
    path: &Path,
    published: &Path,
    skipped: &mut Vec<String>,
) -> Result<LocalModel> {
    let entry = Entry::new(root, path)?;
    let file = entry.open()?;
    let before = file.metadata()?;
    let description = gguf::inspect_file(file)?;
    let after = entry.open()?.metadata()?;
    if (
        before.dev(),
        before.ino(),
        before.len(),
        milliseconds(&before),
    ) != (after.dev(), after.ino(), after.len(), milliseconds(&after))
    {
        return Err(invalid("Model changed during discovery"));
    }
    if !description.valid {
        return Err(invalid(
            description.reason.unwrap_or_else(|| "Invalid GGUF".into()),
        ));
    }
    let relative = path
        .strip_prefix(root)
        .ok()
        .and_then(Path::to_str)
        .ok_or_else(|| invalid("Invalid relative model path"))?;
    let destination = published.join(relative);
    let staged = published != root;
    let mtime = milliseconds(&before);
    let mut model = LocalModel {
        repo_id: local_repo_id(&destination)?,
        revision: "local".into(),
        path: relative.into(),
        size: before.len(),
        resolved_revision: None,
        sha256: None,
        license: None,
        download_url: String::new(),
        local_path: destination.clone(),
        managed_root: published.into(),
        mtime_ms: Some(mtime),
        downloaded_at: mtime,
        standalone: description.role == Role::Main && !is_shard(path),
        description: Some(description),
    };
    match sidecar_at(&entry, &destination, staged) {
        Ok(Some(meta)) => {
            model.repo_id = meta.repo_id;
            model.revision = meta.revision;
            model.path = meta.path;
            model.resolved_revision = meta.resolved_revision.filter(|s| revision_valid(s));
            model.sha256 = meta.sha256.as_deref().and_then(normalized_hash);
            model.license = meta.license;
            model.download_url = meta.download_url.unwrap_or_default();
            model.downloaded_at = meta.downloaded_at.unwrap_or(mtime);
        }
        Ok(None) => (),
        Err(e) if staged => return Err(e),
        Err(e) => skipped.push(format!("{}: metadata ignored ({e})", path.display())),
    }
    Ok(model)
}

pub fn scan(root: &Path) -> Result<Scan> {
    paths::absolute(root)?;
    let mut result = Scan::default();
    let root = match fs::canonicalize(root) {
        Ok(root) => root,
        Err(e) if missing(&e) => return Ok(result),
        Err(e) => return Err(e.into()),
    };
    let mut pending = vec![(root.clone(), 0)];
    let mut candidates = 0;
    'scan: while let Some((path, depth)) = pending.pop() {
        check_active()?;
        let entries = match fs::read_dir(&path) {
            Ok(entries) => entries,
            Err(e) => {
                result.skipped.push(format!("{}: {e}", path.display()));
                continue;
            }
        };
        for entry in entries {
            check_active()?;
            let entry = match entry {
                Ok(entry) => entry,
                Err(e) => {
                    result.skipped.push(format!("{}: {e}", path.display()));
                    continue;
                }
            };
            let path = entry.path();
            let kind = match entry.file_type() {
                Ok(kind) => kind,
                Err(e) => {
                    result.skipped.push(format!("{}: {e}", path.display()));
                    continue;
                }
            };
            if kind.is_symlink() {
                result.skipped.push(format!(
                    "{}: symbolic links are not scanned",
                    path.display()
                ));
            } else if kind.is_dir() {
                if depth < MAX_DEPTH {
                    pending.push((path, depth + 1));
                } else {
                    result
                        .skipped
                        .push(format!("{}: maximum folder depth reached", path.display()));
                }
            } else if kind.is_file() && is_gguf(&path) {
                if candidates == MAX_MODELS {
                    result
                        .skipped
                        .push(format!("Model scan stopped after {MAX_MODELS} GGUF files"));
                    break 'scan;
                }
                candidates += 1;
                match discover(&root, &path, &mut result.skipped) {
                    Ok(model) => result.models.push(model),
                    Err(e) => result.skipped.push(format!("{}: {e}", path.display())),
                }
            }
        }
    }
    result
        .models
        .sort_by(|a, b| a.local_path.cmp(&b.local_path));
    Ok(result)
}

fn missing(error: &io::Error) -> bool {
    matches!(error.raw_os_error(), Some(libc::ENOENT | libc::ENOTDIR))
}

#[cfg(test)]
fn inspect_files(paths: &[PathBuf]) -> Vec<FileState> {
    let mut seen = BTreeSet::new();
    paths
        .iter()
        .filter(|path| seen.insert(*path))
        .map(|path| {
            if paths::absolute(path).is_err() {
                return FileState::Unverified;
            }
            match open_absolute_file(path) {
                Ok(_) => FileState::Available,
                Err(error) if missing(&error) || error.kind() == io::ErrorKind::InvalidData => {
                    FileState::Missing
                }
                Err(_) => FileState::Unverified,
            }
        })
        .collect()
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileIdentity {
    pub path: PathBuf,
    pub size: u64,
    pub mtime_ms: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

pub fn inspect_managed(model: &LocalModel) -> Result<FileIdentity> {
    let entry = Entry::new(&model.managed_root, &model.local_path)?;
    inspect_entry(model, &entry)
}

fn inspect_entry(model: &LocalModel, entry: &Entry) -> Result<FileIdentity> {
    let info = entry.open()?.metadata()?;
    let relative = entry
        .relative()
        .to_str()
        .ok_or_else(|| invalid("Invalid relative model path"))?;
    let local = model.key() == model_key(&local_repo_id(&model.local_path)?, "local", relative);
    let sha = if local {
        None
    } else {
        let value = sidecar(entry, &model.local_path)?
            .ok_or_else(|| invalid("Managed file identity changed"))?;
        if model.key() != model_key(&value.repo_id, &value.revision, &value.path)
            || value.size.is_some_and(|size| size != info.len())
        {
            return Err(invalid("Managed file identity changed"));
        }
        value.sha256.as_deref().and_then(normalized_hash)
    };
    let mtime_ms = milliseconds(&info);
    if model.size != info.len()
        || model.mtime_ms.is_some_and(|old| old != mtime_ms)
        || model
            .sha256
            .as_ref()
            .is_some_and(|hash| Some(hash) != sha.as_ref())
    {
        return Err(invalid("File changed; select it again to confirm"));
    }
    Ok(FileIdentity {
        path: model.local_path.clone(),
        size: info.len(),
        mtime_ms,
        sha256: sha,
    })
}

// The caller holds the same admission gate as service start. This function
// only interprets a record already resolved by the host, never a UI path.
pub fn delete(model: &LocalModel) -> Result<()> {
    if !is_gguf(&model.local_path) {
        return Err(invalid("Expected a GGUF model file"));
    }
    let entry = match Entry::new(&model.managed_root, &model.local_path) {
        Ok(entry) => entry,
        Err(error) if error.code == "missing" => return Ok(()),
        Err(error) => return Err(error),
    };
    match entry.open() {
        Ok(_) => {
            inspect_entry(model, &entry)?;
            entry.remove(false)?;
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(e) => return Err(e.into()),
    }
    entry.remove(true).map_err(|error| {
        Error::new(
            "modelCleanup",
            format!("Model file removed; sidecar cleanup failed: {error}"),
        )
    })?;
    Ok(())
}

#[derive(Default)]
struct CatalogueState {
    files: BTreeMap<PathBuf, LocalModel>,
    during_scan: Option<BTreeSet<PathBuf>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogueSnapshot {
    pub status: &'static str,
    pub models: Vec<LocalModel>,
    pub files: Vec<LocalModel>,
    pub skipped: Vec<String>,
}

pub struct Catalogue {
    owner: PathBuf,
    scan_gate: Mutex<()>,
    state: Mutex<CatalogueState>,
}

impl Catalogue {
    pub fn open(owner: &Path) -> Result<Self> {
        paths::absolute(owner)?;
        let saved: Vec<LocalModel> =
            preferences::read(owner, CATALOGUE).map_err(|e| Error::new("modelCatalogue", e))?;
        let mut files = BTreeMap::new();
        for file in saved {
            paths::relative(&file.managed_root, &file.local_path)?;
            if files.insert(file.local_path.clone(), file).is_some() {
                return Err(invalid("Duplicate path in model catalogue"));
            }
        }
        Ok(Self {
            owner: owner.into(),
            scan_gate: Mutex::new(()),
            state: Mutex::new(CatalogueState {
                files,
                during_scan: None,
            }),
        })
    }

    pub(crate) fn with_exclusive_scan<T>(&self, action: impl FnOnce() -> Result<T>) -> Result<T> {
        let _scan = lock(&self.scan_gate)?;
        action()
    }

    pub fn records(&self) -> Result<Vec<LocalModel>> {
        Ok(lock(&self.state)?.files.values().cloned().collect())
    }

    fn persist(&self, files: &BTreeMap<PathBuf, LocalModel>) -> Result<()> {
        preferences::write(&self.owner, CATALOGUE, files.values().collect::<Vec<_>>())
            .map_err(|e| Error::new("modelCatalogue", e))?;
        Ok(())
    }

    pub fn refresh(&self, custom: Option<&Path>) -> Result<CatalogueSnapshot> {
        self.refresh_with(|| resolve_root(&self.owner, custom, false).and_then(|root| scan(&root)))
    }

    fn refresh_with(&self, discover: impl FnOnce() -> Result<Scan>) -> Result<CatalogueSnapshot> {
        let _scan = lock(&self.scan_gate)?;
        lock(&self.state)?.during_scan = Some(BTreeSet::new());
        let discovered = discover();
        let mut state = lock(&self.state)?;
        let changed = state.during_scan.take().unwrap_or_default();
        check_active()?;
        let mut snapshot = CatalogueSnapshot {
            status: "success",
            models: vec![],
            files: vec![],
            skipped: vec![],
        };
        match discovered {
            Ok(discovered) => {
                snapshot.skipped = discovered.skipped;
                let mut files = state.files.clone();
                let mut touched = false;
                for model in discovered.models {
                    if !changed.contains(&model.local_path) {
                        files.insert(model.local_path.clone(), model);
                        touched = true;
                    }
                }
                if touched {
                    if let Err(e) = self.persist(&files) {
                        snapshot
                            .skipped
                            .push(format!("Models found; catalogue registration failed: {e}"));
                    }
                    state.files = files;
                }
            }
            Err(e) => snapshot
                .skipped
                .push(format!("Models directory discovery failed: {e}")),
        }
        snapshot.files = state.files.values().cloned().collect();
        for file in &snapshot.files {
            let path = &file.local_path;
            match Entry::new(&file.managed_root, path)
                .and_then(|entry| entry.open().map_err(Error::from))
            {
                Ok(_) => snapshot.models.push(file.clone()),
                Err(e) if e.code == "missing" => (),
                Err(e) => snapshot.skipped.push(format!("{}: {e}", path.display())),
            }
        }
        if !snapshot.skipped.is_empty() {
            snapshot.status = "partial";
        }
        Ok(snapshot)
    }

    pub fn record_download(&self, model: LocalModel) -> Result<()> {
        let mut state = lock(&self.state)?;
        inspect_managed(&model)?;
        let path = model.local_path.clone();
        let mut files = state.files.clone();
        files.insert(path.clone(), model);
        self.persist(&files)?;
        state.files = files;
        if let Some(changes) = &mut state.during_scan {
            changes.insert(path);
        }
        Ok(())
    }

    pub fn delete(&self, requested: &LocalModel) -> Result<()> {
        let mut state = lock(&self.state)?;
        let path = &requested.local_path;
        let Some(model) = state.files.get(path) else {
            return Ok(());
        };
        if model.key() != requested.key()
            || model.managed_root != requested.managed_root
            || model.size != requested.size
            || model.mtime_ms != requested.mtime_ms
            || model.sha256 != requested.sha256
        {
            return Err(invalid("Model registration changed"));
        }
        // Retrying a partial cleanup after file deletion must not revive the
        // old registration from a concurrent scan.
        if let Some(changes) = &mut state.during_scan {
            changes.insert(path.clone());
        }
        let model = state
            .files
            .get(path)
            .ok_or_else(|| invalid("Model registration changed"))?;
        delete(model)?;
        let mut files = state.files.clone();
        files.remove(path);
        self.persist(&files).map_err(|e| {
            Error::new(
                "modelCleanup",
                format!("File deleted; retry catalogue cleanup: {e}"),
            )
        })?;
        state.files = files;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
