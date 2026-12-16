//! ProjectMerge.ts and ProjectRegistry.inspectRecovery. Only directory entry
//! names are needed to detect ambiguous IDs. Never read user memory bodies.
use super::{Checked, PREVIOUS, PRIMARY, is_uuid, read};
use rustix::fs::{Dir, FileType, Mode, OFlags, open, openat};
use rustix::io::Errno;
use serde_json::{Value, json};
use std::{collections::HashSet, path::Path};

const CAPACITY: &str = "project_merge_capacity";
const SCAN: &str = "project_merge_scan_failed";

fn entries(root: &Path, parts: &[&str]) -> Checked<Option<Dir>> {
    let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::DIRECTORY | OFlags::NOFOLLOW;
    let mut current = open(root, flags, Mode::empty()).map_err(|_| SCAN)?;
    for part in parts {
        current = match openat(&current, *part, flags, Mode::empty()) {
            Ok(dir) => dir,
            Err(Errno::NOENT) => return Ok(None),
            Err(_) => return Err(SCAN),
        };
    }
    Dir::new(current).map(Some).map_err(|_| SCAN)
}

pub(super) fn validate_merge(root: &Path, members: &[&Value]) -> Checked<()> {
    if members.len() > 64 {
        return Err(CAPACITY);
    }
    let mut ids = HashSet::new();
    for member in members {
        let id = member["id"].as_str().filter(|s| is_uuid(s)).ok_or(SCAN)?;
        let Some(records) = entries(root, &["projects", id, "records"])? else {
            continue;
        };
        for entry in records {
            let entry = entry.map_err(|_| SCAN)?;
            let Some(id) = entry
                .file_name()
                .to_str()
                .ok()
                .and_then(|s| s.strip_suffix(".json"))
            else {
                continue;
            };
            if !is_uuid(id) {
                continue;
            }
            if !ids.insert(id.to_ascii_lowercase()) {
                return Err("project_merge_duplicate_ids");
            }
            if ids.len() > 100_000 {
                return Err(CAPACITY);
            }
        }
    }
    Ok(())
}
fn projects(root: &Path) -> Checked<Vec<String>> {
    let mut found = Vec::new();
    if let Some(items) = entries(root, &["projects"])? {
        for entry in items {
            let entry = entry.map_err(|_| SCAN)?;
            if entry.file_type() == FileType::Directory
                && let Ok(id) = entry.file_name().to_str()
                && is_uuid(id)
            {
                found.push(id.to_owned())
            }
        }
    }
    found.sort();
    Ok(found)
}
pub fn inspect(root: &Path) -> Value {
    let snapshot = |name: &str| match read(&root.join(name)) {
        Ok(Some(v)) => {
            let ids: Vec<_> = v["projects"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|p| &p["id"])
                .collect();
            json!({"status":"valid","revision":v["revision"],"projectIds":ids})
        }
        Ok(None) => json!({"status":"missing"}),
        Err(code) => json!({"status":"invalid","error_code":code}),
    };
    let primary = snapshot(PRIMARY);
    let previous = snapshot(PREVIOUS);
    let mut warnings = Vec::new();
    let ids = projects(root).unwrap_or_else(|_| {
        warnings.push(json!({"code":"project_directories_unavailable"}));
        vec![]
    });
    let unmapped = |doc: &Value| {
        let known: HashSet<_> = doc["projectIds"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        ids.iter()
            .filter(|id| !known.contains(id.as_str()))
            .collect::<Vec<_>>()
    };
    json!({"outcome":"success","data":{"primary":primary,"previous":previous,"projectDirectoryIds":ids,
        "unmappedProjectIds":unmapped(&primary),"unmappedAfterPreviousRestore":unmapped(&previous),"warnings":warnings}})
}
