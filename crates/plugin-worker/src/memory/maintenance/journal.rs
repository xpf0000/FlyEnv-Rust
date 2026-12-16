//! Version-two restore journal. Only payload entries move. The worker's
//! root directory and lock inode stay live across every phase and rollback.
use super::{
    Checked, FAILED, INVALID, MAX_ENTRIES, MAX_MANIFEST, OWNER, REQUIRED, backup,
    directory::Directory, failure,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};
use uuid::Uuid;

const STAGE: &str = ".memory-restore-stage-";
const PREVIOUS: &str = ".memory-restore-previous-";

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Phase {
    Moving,
    Installing,
    Committed,
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Journal {
    version: u8,
    root: PathBuf,
    stage: PathBuf,
    rollback: PathBuf,
    phase: Phase,
    original_names: Vec<String>,
    incoming_names: Vec<String>,
}

fn journal_name(root: &Path) -> Checked<String> {
    let name = root.file_name().and_then(|s| s.to_str()).ok_or(REQUIRED)?;
    Ok(format!(".{name}.memory-restore.json"))
}
fn valid_names(names: &[String]) -> bool {
    let mut seen = HashSet::new();
    names.len() <= MAX_ENTRIES
        && names.iter().all(|s| {
            backup::valid(s) && !s.contains('/') && !s.eq_ignore_ascii_case(OWNER) && seen.insert(s)
        })
}
fn scratch<'a>(parent: &Directory, path: &'a Path, prefix: &str) -> Checked<&'a str> {
    let name = path.file_name().and_then(|s| s.to_str()).ok_or(REQUIRED)?;
    if parent.path.join(name).as_os_str() != path.as_os_str()
        || !name
            .strip_prefix(prefix)
            .is_some_and(|s| s.len() == 36 && s.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-'))
    {
        return Err(REQUIRED);
    }
    Ok(name)
}
fn save(parent: &Directory, journal: &Journal) -> Checked<()> {
    let bytes = serde_json::to_vec(journal).map_err(|_| FAILED)?;
    if bytes.len() > MAX_MANIFEST {
        return Err(INVALID);
    }
    parent.save(
        &journal_name(&journal.root)?,
        &bytes,
        journal.phase == Phase::Moving,
    )
}

fn rollback(
    root: &Directory,
    parent: &Directory,
    journal: &Journal,
    stage: &str,
    previous: &str,
) -> Checked<()> {
    if journal.phase == Phase::Installing {
        let staged = parent.child(stage)?;
        // Repeated recovery can find the original already returned to root.
        // An incoming entry still in staging must then be left untouched.
        for name in &journal.incoming_names {
            if staged.kind(name)?.is_none() {
                root.move_to(name, &staged, name)?;
            }
        }
        staged.sync()?;
    }
    let old = parent.child(previous)?;
    for name in &journal.original_names {
        if old.kind(name)?.is_some() {
            old.move_to(name, root, name)?;
        } else if root.kind(name)?.is_none() {
            return Err(REQUIRED);
        }
    }
    old.sync()?;
    root.sync()
}

fn discard(parent: &Directory, name: &str, payload: &[String]) -> Checked<()> {
    if parent.kind(name)?.is_none() {
        return Ok(());
    }
    let dir = parent.child(name)?;
    let expected = payload.iter().collect::<HashSet<_>>();
    if !dir.names()?.iter().all(|s| expected.contains(s)) {
        return Err(REQUIRED);
    }
    dir.discard()
}

#[derive(Default)]
pub(super) struct Recovery {
    committed: bool,
    warning: bool,
}

pub(super) fn recover(root: &Path) -> Checked<Recovery> {
    let parent = Directory::open(root.parent().ok_or(REQUIRED)?)?;
    let name = journal_name(root)?;
    if parent.kind(&name)?.is_none() {
        return Ok(Recovery::default());
    }
    let journal: Journal =
        serde_json::from_slice(&parent.read(&name, MAX_MANIFEST)?).map_err(|_| REQUIRED)?;
    if journal.version != 2
        || journal.root.as_os_str() != root.as_os_str()
        || journal.stage == root
        || journal.rollback == root
        || !valid_names(&journal.original_names)
        || !valid_names(&journal.incoming_names)
    {
        return Err(REQUIRED);
    }
    let current = Directory::open(root)?;
    let stage = scratch(&parent, &journal.stage, STAGE)?;
    let previous = scratch(&parent, &journal.rollback, PREVIOUS)?;
    let committed = journal.phase == Phase::Committed;
    if !committed {
        rollback(&current, &parent, &journal, stage, previous)?;
    }
    // A verified data decision survives auxiliary cleanup failures.
    let cleared = parent.remove(&name).is_ok();
    let mut warning = !cleared || parent.sync().is_err();
    if cleared {
        warning |= discard(&parent, stage, &journal.incoming_names).is_err();
        warning |= discard(&parent, previous, &journal.original_names).is_err();
    }
    Ok(Recovery { committed, warning })
}

fn install(
    root: &Path,
    parent: &Directory,
    stage: &Directory,
    previous: &Directory,
) -> Checked<()> {
    let current = Directory::open(root)?;
    let original_names = current
        .names()?
        .into_iter()
        .filter(|s| s != OWNER)
        .collect::<Vec<_>>();
    let incoming_names = stage.names()?;
    if !valid_names(&original_names) || !valid_names(&incoming_names) {
        return Err(INVALID);
    }
    let mut journal = Journal {
        version: 2,
        root: root.into(),
        stage: stage.path.clone(),
        rollback: previous.path.clone(),
        phase: Phase::Moving,
        original_names,
        incoming_names,
    };
    save(parent, &journal)?;
    for name in &journal.original_names {
        current.move_to(name, previous, name)?;
    }
    previous.sync()?;
    current.sync()?;
    journal.phase = Phase::Installing;
    save(parent, &journal)?;
    for name in &journal.incoming_names {
        stage.move_to(name, &current, name)?;
    }
    current.sync()?;
    stage.sync()?;
    journal.phase = Phase::Committed;
    save(parent, &journal)
}

fn failed(code: &str, safety: Option<Value>) -> Value {
    let mut result = failure(code);
    if let Some(mut data) = safety {
        data["safetyBackupPath"] = data["path"].clone();
        result["data"] = data;
    }
    result
}
fn attempt(root: &Path, source: &Path, parent: &Directory) -> Value {
    let mut safety = None;
    let mut incoming = None;
    let mut stage = None;
    let mut previous = None;
    let apply = (|| -> Checked<()> {
        let target = stage.insert(parent.make(&format!("{STAGE}{}", Uuid::new_v4()))?);
        incoming = Some(backup::stage(source, target)?);
        safety = Some(backup::create(root, &parent.path)?);
        let old = previous.insert(parent.make(&format!("{PREVIOUS}{}", Uuid::new_v4()))?);
        install(root, parent, target, old)
    })();
    // Before the initial journal, we own only staging and an empty rollback
    // directory. Later cleanup belongs exclusively to journal recovery.
    let logged = journal_name(root).and_then(|n| parent.kind(&n));
    if logged == Ok(None) {
        if let Some(dir) = stage {
            let _ = dir.discard();
        }
        if let Some(dir) = previous
            && dir.names().is_ok_and(|names| names.is_empty())
        {
            let _ = dir.discard();
        }
        return failed(
            if apply.is_err() {
                "restore_failed"
            } else {
                REQUIRED
            },
            safety,
        );
    }
    // Re-read the decision even when the final journal directory sync failed.
    let Ok(decision) = recover(root) else {
        return failed(REQUIRED, safety);
    };
    if !decision.committed {
        return failed("restore_failed", safety);
    }
    let (Some(mut data), Some(saved)) = (incoming, safety) else {
        return failure(REQUIRED);
    };
    data["safetyBackupPath"] = saved["path"].clone();
    let mut warnings = saved["warnings"].as_array().cloned().unwrap_or_default();
    if decision.warning {
        warnings.push(json!("restore_cleanup_warning"));
    }
    if !warnings.is_empty() {
        data["warnings"] = Value::Array(warnings);
    }
    json!({"outcome":"success","data":data})
}

pub(super) fn restore(root: &Path, source: &Path) -> Value {
    if !source.is_absolute() {
        return failure(INVALID);
    }
    let Ok(source) = source.canonicalize() else {
        return failure(FAILED);
    };
    if source.starts_with(root) || root.starts_with(&source) {
        return failure("backup_location_invalid");
    }
    let Some(parent) = root.parent().and_then(|p| Directory::open(p).ok()) else {
        return failure(FAILED);
    };
    let Ok(name) = journal_name(root) else {
        return failure(REQUIRED);
    };
    if parent.kind(&name) != Ok(None) {
        return failure(REQUIRED);
    }
    attempt(root, &source, &parent)
}
