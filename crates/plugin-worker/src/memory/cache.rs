//! ScopeCache.ts. Index only current metadata, never the Markdown bodies.
use super::{projects::Scope, record, search::Snapshot, validation::is_uuid};
use serde_json::{Value, json};
use std::{collections::VecDeque, fs, io, os::unix::fs::MetadataExt, sync::Mutex, thread};

const CACHE: usize = 4 * 1024 * 1024;
const READ: usize = 8 * 1024 * 1024;
const RECORD: usize = 256 * 1024;
const UNAVAILABLE: &str = "scope_unavailable";
type Checked<T> = Result<T, &'static str>;
type Identity = Option<(u64, u64)>;
fn identity(path: &std::path::Path) -> Checked<Identity> {
    match path.symlink_metadata() {
        Ok(m) if m.is_dir() => Ok(Some((m.dev(), m.ino()))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        _ => Err(UNAVAILABLE),
    }
}
fn roots(scope: &Scope) -> Checked<[Identity; 2]> {
    Ok([
        identity(&scope.path)?,
        identity(&scope.path.join("records"))?,
    ])
}
struct Entry {
    size: usize,
    roots: [Identity; 2],
    value: Snapshot,
}
fn store(entries: &mut VecDeque<Entry>, mut index: usize, mut entry: Entry) -> Checked<()> {
    entry.size =
        serde_json::to_vec(&json!({"records":entry.value.records,"warnings":entry.value.warnings}))
            .map_err(|_| UNAVAILABLE)?
            .len();
    if entry.size > CACHE {
        return Err("capacity_exceeded");
    }
    let mut bytes: usize = entries.iter().map(|e| e.size).sum();
    while bytes + entry.size > CACHE {
        bytes -= entries.pop_front().ok_or(UNAVAILABLE)?.size;
        index = index.saturating_sub(1);
    }
    entries.insert(index, entry);
    Ok(())
}
#[derive(Default)]
pub struct Cache(Mutex<VecDeque<Entry>>);
impl Cache {
    pub fn clear(&self) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
    pub fn invalidate(&self, key: &str) {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|v| v.value.key != key);
    }
    pub fn publish(&self, scope: &Scope, id: &str) -> Checked<()> {
        let mut entries = self.0.lock().map_err(|_| UNAVAILABLE)?;
        let Some(index) = entries.iter().position(|v| v.value.key == scope.key) else {
            return Ok(());
        };
        let mut entry = entries.remove(index).ok_or(UNAVAILABLE)?;
        let after = roots(scope)?;
        if entry.roots != after {
            return Ok(());
        }
        let (doc, _) = record::read_document(&scope.path, id, None)?.ok_or(UNAVAILABLE)?;
        if doc.get("operation").is_some() {
            return Ok(());
        }
        let hit = metadata(&doc["current"], &scope.key);
        if !entry.value.records.contains(&hit) {
            entry.value.records.retain(|v| v["id"] != id);
            entry.value.records.push(hit);
            entry.value.generation = uuid::Uuid::new_v4().to_string();
        }
        entry.roots = after;
        store(&mut entries, index, entry)
    }
    pub fn snapshot(&self, scope: &Scope) -> Checked<Snapshot> {
        scope.prepare(false)?;
        let warnings = record::recover(&scope.path)?;
        let before = roots(scope)?;
        let mut entries = self.0.lock().map_err(|_| UNAVAILABLE)?;
        entries.retain(|entry| entry.value.key != scope.key || entry.roots == before);
        let mut snapshot = if let Some(cached) = entries.iter().find(|e| e.value.key == scope.key) {
            cached.value.clone()
        } else {
            drop(entries);
            let value = load(scope)?;
            if roots(scope)? != before {
                return Err(UNAVAILABLE);
            }
            entries = self.0.lock().map_err(|_| UNAVAILABLE)?;
            let index = entries.len();
            store(
                &mut entries,
                index,
                Entry {
                    size: 0,
                    roots: before,
                    value: value.clone(),
                },
            )?;
            value
        };
        snapshot.warnings.extend(warnings);
        Ok(snapshot)
    }
}
fn metadata(current: &Value, key: &str) -> Value {
    let mut hit = json!({});
    for field in [
        "id",
        "revision",
        "type",
        "topic",
        "title",
        "summary",
        "tags",
        "source",
        "created_at",
        "updated_at",
        "status",
        "pinned",
        "expires_at",
        "occurred_at",
    ] {
        if let Some(value) = current.get(field) {
            hit[field] = value.clone()
        }
    }
    if let Some(id) = key.strip_prefix("project:") {
        hit["scope"] = json!("project");
        hit["projectId"] = json!(id);
    } else {
        hit["scope"] = json!("global")
    }
    hit
}
fn warn(warnings: &mut Vec<Value>, warning: Value) {
    match warnings.len() {
        0..=98 => warnings.push(warning),
        99 => warnings.push(json!({"code":"warnings_truncated"})),
        _ => {}
    }
}
fn load(scope: &Scope) -> Checked<Snapshot> {
    let mut snapshot = Snapshot {
        key: scope.key.clone(),
        generation: uuid::Uuid::new_v4().to_string(),
        records: vec![],
        warnings: vec![],
    };
    let path = scope.path.join("records");
    match path.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(snapshot),
        Ok(m) if m.is_dir() => {}
        _ => return Err(UNAVAILABLE),
    }
    let mut total = 0;
    let mut files = vec![];
    for entry in fs::read_dir(path).map_err(|_| UNAVAILABLE)? {
        let entry = entry.map_err(|_| UNAVAILABLE)?;
        let name = entry.file_name();
        let Some(id) = name.to_str().and_then(|s| s.strip_suffix(".json")) else {
            continue;
        };
        if !is_uuid(id) || !entry.file_type().is_ok_and(|t| t.is_file()) {
            warn(
                &mut snapshot.warnings,
                json!({"code":"invalid_record_file"}),
            );
            continue;
        }
        let Ok(meta) = entry.path().symlink_metadata() else {
            warn(
                &mut snapshot.warnings,
                json!({"code":"record_unavailable","id":id}),
            );
            continue;
        };
        let size = meta.len() as usize;
        if size > RECORD {
            warn(
                &mut snapshot.warnings,
                json!({"code":"record_too_large","id":id}),
            );
            continue;
        }
        if size == 0 {
            warn(
                &mut snapshot.warnings,
                json!({"code":"record_corrupt","id":id}),
            );
            continue;
        }
        total += size;
        if total > READ {
            return Err("capacity_exceeded");
        }
        files.push((id.to_owned(), size));
    }
    let chunks = files.len().div_ceil(4).max(1);
    thread::scope(|group| -> Checked<()> {
        let mut jobs = vec![];
        for chunk in files.chunks(chunks) {
            jobs.push(group.spawn(move || {
                let mut warnings = vec![];
                let mut hits = vec![];
                for (id, size) in chunk {
                    match record::read_document(&scope.path, id, Some(*size)) {
                        Ok(Some((doc, _))) if doc.get("operation").is_none() => {
                            hits.push(metadata(&doc["current"], &scope.key))
                        }
                        Err(code) => warn(&mut warnings, json!({"code":code,"id":id})),
                        _ => {}
                    }
                }
                (hits, warnings)
            }));
        }
        for job in jobs {
            let (hits, warnings) = job.join().map_err(|_| UNAVAILABLE)?;
            snapshot.records.extend(hits);
            for warning in warnings {
                warn(&mut snapshot.warnings, warning)
            }
        }
        Ok(())
    })?;
    Ok(snapshot)
}
