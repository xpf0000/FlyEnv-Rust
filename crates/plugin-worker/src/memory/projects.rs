//! ProjectRegistry.ts. Project paths locate scopes but never hold memory data.
mod relink;
mod scan;
#[cfg(test)]
mod tests;
use super::{failure, validation::is_uuid};
pub(super) use relink::Relink;
pub(super) use scan::inspect;
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::{Path, PathBuf},
};
const MAX: usize = 4 * 1024 * 1024;
const CORRUPT: &str = "project_registry_corrupt";
const MISSING: &str = "project_registry_missing";
const UNAVAILABLE: &str = "project_registry_unavailable";
const PRIMARY: &str = "projects.json";
const PREVIOUS: &str = "projects.previous.json";
type Checked<T> = Result<T, &'static str>;

fn validate(doc: &Value) -> Checked<()> {
    if !matches!(doc["schema_version"].as_u64(), Some(1 | 2)) {
        return Err("project_registry_schema_unsupported");
    }
    if !matches!(doc["revision"].as_u64(), Some(0..=9007199254740991)) {
        return Err(CORRUPT);
    }
    let entries = doc["projects"].as_array().ok_or(CORRUPT)?;
    let mut ids = HashSet::new();
    let mut paths = HashSet::new();
    let mut groups = HashMap::new();
    for entry in entries {
        let id = entry["id"].as_str().ok_or(CORRUPT)?;
        let path = entry["canonical_path"].as_str().ok_or(CORRUPT)?;
        let name = entry["name"].as_str().ok_or(CORRUPT)?;
        let date = entry["created_at"].as_str().ok_or(CORRUPT)?;
        let absolute = path.starts_with(['/', '\\'])
            || (path.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
                && matches!(path.as_bytes().get(1..3), Some(b":/" | b":\\")));
        if !is_uuid(id)
            || !ids.insert(id.to_ascii_lowercase())
            || name.is_empty()
            || name.encode_utf16().count() > 8192
            || !absolute
            || path.contains('\0')
            || chrono::DateTime::parse_from_rfc3339(date).is_err()
        {
            return Err(CORRUPT);
        }
        if let Some(merged) = entry.get("merged_into") {
            if doc["schema_version"] != 2 || merged.as_str().is_none_or(|s| !is_uuid(s) || s == id)
            {
                return Err(CORRUPT);
            }
        } else {
            if !paths.insert(path) {
                return Err(CORRUPT);
            }
            groups.insert(id, 1);
        }
    }
    for entry in entries {
        if let Some(parent) = entry["merged_into"].as_str() {
            let count = groups.get_mut(parent).ok_or(CORRUPT)?;
            *count += 1;
            if *count > 64 {
                return Err(CORRUPT);
            }
        }
    }
    Ok(())
}

fn read(path: &Path) -> Checked<Option<Value>> {
    let options = rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK;
    let file = match OpenOptions::new()
        .read(true)
        .custom_flags(options.bits() as i32)
        .open(path)
    {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(UNAVAILABLE),
    };
    let m = file.metadata().map_err(|_| UNAVAILABLE)?;
    if !m.is_file() || m.len() > MAX as u64 {
        return Err(CORRUPT);
    }
    let mut bytes = Vec::new();
    file.take(MAX as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| UNAVAILABLE)?;
    if bytes.len() > MAX {
        return Err(CORRUPT);
    }
    let doc = serde_json::from_slice(&bytes).map_err(|_| CORRUPT)?;
    validate(&doc)?;
    Ok(Some(doc))
}
fn load(root: &Path) -> Checked<Value> {
    if let Some(value) = read(&root.join(PRIMARY))? {
        return Ok(value);
    }
    if !missing(&root.join(PREVIOUS))? {
        return Err(MISSING);
    }
    let projects = root.join("projects");
    if !missing(&projects)?
        && (projects.is_symlink()
            || fs::read_dir(projects)
                .map_err(|_| UNAVAILABLE)?
                .next()
                .is_some())
    {
        return Err(MISSING);
    }
    Ok(json!({"schema_version":1,"revision":0,"projects":[]}))
}
fn missing(path: &Path) -> Checked<bool> {
    match path.symlink_metadata() {
        Ok(_) => Ok(false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(true),
        _ => Err(UNAVAILABLE),
    }
}
fn replace(root: &Path, file: &str, bytes: &[u8]) -> Checked<()> {
    let error = "project_registration_failed";
    let target = root.join(file);
    if !missing(&target)? && !target.symlink_metadata().is_ok_and(|m| m.is_file()) {
        return Err(error);
    }
    let mut stage = tempfile::NamedTempFile::new_in(root).map_err(|_| error)?;
    stage
        .write_all(bytes)
        .and_then(|_| stage.as_file().sync_all())
        .map_err(|_| error)?;
    stage.persist(target).map_err(|_| error)?;
    #[cfg(test)]
    if tests::UNCERTAIN.get() == file {
        tests::UNCERTAIN.set("");
        return Err("project_registration_unknown");
    }
    File::open(root)
        .and_then(|f| f.sync_all())
        .map_err(|_| "project_registration_unknown")
}
fn persist(root: &Path, old: &Value, next: &Value) -> Checked<()> {
    validate(next)?;
    let bytes = serde_json::to_vec(next).map_err(|_| CORRUPT)?;
    if bytes.len() > MAX {
        return Err("project_registry_capacity_exceeded");
    }
    if &load(root)? != old {
        return Err("project_registry_changed");
    }
    replace(root, PREVIOUS, old.to_string().as_bytes())
        .map_err(|_| "project_previous_save_failed")?;
    replace(root, PRIMARY, &bytes)
}
#[derive(Debug)]
pub struct Scope {
    pub key: String,
    pub path: PathBuf,
}
impl Scope {
    pub fn global(root: &Path) -> Self {
        Self {
            key: "global".into(),
            path: root.join("global"),
        }
    }
    fn project(root: &Path, id: &str) -> Self {
        Self {
            key: format!("project:{id}"),
            path: root.join("projects").join(id),
        }
    }
    pub fn prepare(&self, write: bool) -> Checked<()> {
        let parent = self.path.parent().ok_or(UNAVAILABLE)?;
        if missing(parent)? && write {
            // Another scope may create the common projects directory concurrently.
            if let Err(e) = fs::DirBuilder::new().mode(0o700).create(parent)
                && e.kind() != std::io::ErrorKind::AlreadyExists
            {
                return Err(UNAVAILABLE);
            }
        }
        if (!missing(parent)? && !parent.symlink_metadata().is_ok_and(|m| m.is_dir()))
            || (!missing(&self.path)? && !self.path.symlink_metadata().is_ok_and(|m| m.is_dir()))
        {
            return Err(UNAVAILABLE);
        }
        Ok(())
    }
}
pub fn resolve(
    root: &Path,
    raw: &Value,
    store: bool,
    by_id: Option<&str>,
) -> Result<Vec<Scope>, Value> {
    if raw["scope"] == "global" {
        return Ok(vec![Scope::global(root)]);
    }
    let mut canonical = String::new();
    if let Some(id) = by_id {
        if !is_uuid(id) {
            return Err(failure("invalid_project_id"));
        }
    } else {
        let path = Path::new(raw["project_path"].as_str().unwrap_or_default());
        if !path.is_absolute() || !path.is_dir() {
            return Err(failure("invalid_project_path"));
        }
        canonical = path
            .canonicalize()
            .ok()
            .and_then(|s| s.into_os_string().into_string().ok())
            .ok_or_else(|| failure("invalid_project_path"))?;
    }
    let doc = load(root).map_err(failure)?;
    let entries = doc["projects"].as_array().ok_or_else(|| failure(CORRUPT))?;
    if let Some(entry) = entries.iter().find(|p| match by_id {
        Some(id) => p["id"] == id,
        None => p["merged_into"].is_null() && p["canonical_path"] == canonical,
    }) {
        let id = entry["id"].as_str().ok_or_else(|| failure(CORRUPT))?;
        let group = entry["merged_into"].as_str().unwrap_or(id);
        let mut children: Vec<_> = entries
            .iter()
            .filter(|e| e["merged_into"] == group || e["id"] == group)
            .map(|p| p["id"].as_str().ok_or_else(|| failure(CORRUPT)))
            .collect::<Result<_, _>>()?;
        children.sort_by_key(|&k| (k != id, k != group, k));
        return Ok(children
            .into_iter()
            .map(|key| Scope::project(root, key))
            .collect());
    }
    if by_id.is_some() {
        return Err(failure("project_not_found"));
    }
    let path = Path::new(&canonical);
    let mut candidates = Vec::new();
    for entry in entries {
        let name = entry["canonical_path"]
            .as_str()
            .ok_or_else(|| failure(CORRUPT))?;
        let parent = Path::new(name);
        if entry["merged_into"].is_null() && path != parent && path.starts_with(parent) {
            candidates.push((name, &entry["name"]));
        }
    }
    candidates.sort_by_key(|(name, _)| std::cmp::Reverse(name.encode_utf16().count()));
    if !store || (!candidates.is_empty() && raw["create_project"] != true) {
        let mut err = failure(if store {
            "project_selection_required"
        } else {
            "project_unregistered"
        });
        if !candidates.is_empty() {
            err["project_candidates"] = Value::Array(
                candidates
                    .into_iter()
                    .map(|(path, name)| json!({"name":name,"project_path":path}))
                    .collect(),
            )
        }
        return Err(err);
    }
    let id = uuid::Uuid::new_v4().to_string();
    let mut next = doc.clone();
    next["revision"] = json!(doc["revision"].as_u64().ok_or_else(|| failure(CORRUPT))? + 1);
    next["projects"].as_array_mut().ok_or_else(|| failure(CORRUPT))?.push(json!({"name":path.file_name().and_then(|s|s.to_str()).unwrap_or(&canonical),
        "id":id,"canonical_path":canonical,"created_at":chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis,true)}));
    persist(root, &doc, &next).map_err(|code| {
        let mut err = failure(code);
        if code == "project_registration_unknown" {
            err["outcome"] = json!("unknown")
        }
        err
    })?;
    Ok(vec![Scope::project(root, &id)])
}
pub fn list(root: &Path) -> Result<Value, &'static str> {
    let map = load(root)?;
    let projects = map["projects"].as_array().ok_or(CORRUPT)?;
    let mut values = vec![];
    for project in projects.iter().filter(|p| p["merged_into"].is_null()) {
        let path = Path::new(project["canonical_path"].as_str().ok_or(CORRUPT)?);
        let status = if !path.is_absolute() {
            "missing"
        } else {
            match path.metadata().and_then(|m| {
                if m.is_dir() {
                    path.canonicalize().map(Some)
                } else {
                    Ok(None)
                }
            }) {
                Ok(Some(real)) if real.as_os_str() == path.as_os_str() => "available",
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => "unavailable",
                _ => "missing",
            }
        };
        let mut row = json!({"projectId":project["id"],"name":project["name"],"project_path":path,"path_status":status});
        let mut merged: Vec<_> = projects
            .iter()
            .filter(|p| p["merged_into"] == project["id"])
            .filter_map(|p| p["id"].as_str())
            .collect();
        merged.sort();
        if !merged.is_empty() {
            row["mergedProjectIds"] = json!(merged)
        }
        values.push(row);
    }
    Ok(json!({"outcome":"success","data":values}))
}
