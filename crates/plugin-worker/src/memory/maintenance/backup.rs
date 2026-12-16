//! Version-one flyenv-ai-memory snapshots. Files are checked individually
//! before they can enter a restore staging directory.
use super::{Checked, FAILED, INVALID, MAX_ENTRIES, MAX_MANIFEST, OWNER, directory::Directory};
use chrono::{DateTime, SecondsFormat, Utc};
use rustix::fs::FileType;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::HashSet, path::Path};
use uuid::Uuid;

const MAX_FILE: usize = 64 * 1024 * 1024;
const MAX_TOTAL: usize = 2 * 1024 * 1024 * 1024;
const FORMAT: &str = "flyenv-ai-memory";

#[derive(Serialize, Deserialize)]
struct Entry {
    path: String,
    bytes: usize,
    sha256: String,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    format: String,
    version: u8,
    created_at: String,
    directories: Vec<String>,
    files: Vec<Entry>,
}

pub(super) fn valid(name: &str) -> bool {
    name.encode_utf16().count() < 8192
        && !name.contains(['\\', '\0', ':'])
        && name.split('/').all(|s| !matches!(s, "" | "." | ".."))
}

fn scan(root: &Directory, ignore_owner: bool) -> Checked<(Vec<String>, Vec<String>)> {
    let mut pending = vec![String::new()];
    let mut names_bytes = 0;
    let (mut directories, mut files) = (vec![], vec![]);
    while let Some(prefix) = pending.pop() {
        let (dir, _) = root.parent_of(&prefix)?;
        for name in dir.names()? {
            if prefix.is_empty() && name.eq_ignore_ascii_case(OWNER) {
                if ignore_owner && name == OWNER {
                    continue;
                }
                return Err(INVALID);
            }
            let full = format!("{prefix}{name}");
            // The manifest must contain every path. Avoid expanding deep
            // trees far beyond what a v1 reader can ever accept.
            names_bytes += full.len();
            if names_bytes > MAX_MANIFEST
                || !valid(&full)
                || files.len() + directories.len() >= MAX_ENTRIES
            {
                return Err(INVALID);
            }
            match dir.kind(&name)? {
                Some(FileType::Directory) => {
                    pending.push(format!("{full}/"));
                    directories.push(full);
                }
                Some(FileType::RegularFile) => files.push(full),
                Some(FileType::Symlink) => return Err("backup_symlink"),
                _ => return Err(INVALID),
            }
        }
    }
    for names in [&mut directories, &mut files] {
        names.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    }
    Ok((directories, files))
}

fn make_tree(root: &Directory, dirs: &[String]) -> Checked<()> {
    for path in dirs {
        let (parent, name) = root.parent_of(path)?;
        parent.make(name)?;
    }
    Ok(())
}

fn copy(
    source: &Directory,
    target: &Directory,
    path: &str,
    total: &mut usize,
    expected: Option<&Entry>,
) -> Checked<Entry> {
    let (origin, name) = source.parent_of(path)?;
    let bytes = origin.read(name, MAX_FILE)?;
    *total += bytes.len();
    if *total > MAX_TOTAL {
        return Err("backup_too_large");
    }
    let sha256 = format!("{:x}", Sha256::digest(&bytes));
    if expected.is_some_and(|v| v.bytes != bytes.len() || v.sha256 != sha256) {
        return Err(INVALID);
    }
    let (parent, name) = target.parent_of(path)?;
    parent.write(name, &bytes)?;
    Ok(Entry {
        path: path.to_owned(),
        bytes: bytes.len(),
        sha256,
    })
}

pub(super) fn create(root: &Path, parent: &Path) -> Checked<Value> {
    if !parent.is_absolute() {
        return Err("backup_location_invalid");
    }
    let destination = parent.canonicalize().map_err(|_| FAILED)?;
    if destination.starts_with(root.canonicalize().map_err(|_| FAILED)?) {
        return Err("backup_location_invalid");
    }
    let source = Directory::open(root)?;
    let parent = Directory::open(&destination)?;
    let stamp = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
    let name = format!(
        "AI-Memory-{}-{}",
        stamp.replace([':', '.'], "-"),
        &Uuid::new_v4().to_string()[..8]
    );
    let temporary = format!("{name}.incomplete");
    let stage = parent.make(&temporary)?;
    let result = (|| {
        let data = stage.make("data")?;
        let (directories, paths) = scan(&source, true)?;
        make_tree(&data, &directories)?;
        let mut files = Vec::with_capacity(paths.len());
        let mut total = 0;
        for path in paths {
            files.push(copy(&source, &data, &path, &mut total, None)?);
        }
        let manifest = Manifest {
            format: FORMAT.into(),
            version: 1,
            created_at: stamp,
            directories,
            files,
        };
        let bytes = serde_json::to_vec(&manifest).map_err(|_| FAILED)?;
        if bytes.len() > MAX_MANIFEST {
            return Err("backup_too_large");
        }
        stage.write("manifest.json", &bytes)?;
        data.sync()?;
        stage.sync()?;
        source.verify()?;
        stage.verify()?;
        parent.move_to(&temporary, &parent, &name)?;
        let mut receipt = json!({"path":destination.join(&name),"createdAt":manifest.created_at,"files":manifest.files.len(),"bytes":total});
        if parent.sync().is_err() {
            receipt["warnings"] = json!(["backup_sync_warning"]);
        }
        Ok(receipt)
    })();
    if result.is_err() {
        let _ = stage.discard();
    }
    result
}

pub(super) fn stage(source: &Path, stage: &Directory) -> Checked<Value> {
    let source = Directory::open(source)?;
    let manifest: Manifest = serde_json::from_slice(&source.read("manifest.json", MAX_MANIFEST)?)
        .map_err(|_| INVALID)?;
    if manifest.format != FORMAT
        || manifest.version != 1
        || DateTime::parse_from_rfc3339(&manifest.created_at).is_err()
        || manifest.files.len() + manifest.directories.len() > MAX_ENTRIES
    {
        return Err(INVALID);
    }
    let data = source.child("data")?;
    let (directories, files) = scan(&data, false)?;
    let mut expected_dirs = directories.iter().collect::<HashSet<_>>();
    let mut expected_files = files.iter().collect::<HashSet<_>>();
    for name in manifest.directories {
        if !expected_dirs.remove(&name) {
            return Err(INVALID);
        }
    }
    for item in &manifest.files {
        if !expected_files.remove(&item.path)
            || item.bytes > MAX_FILE
            || item.sha256.len() != 64
            || !item
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
        {
            return Err(INVALID);
        }
    }
    if !expected_dirs.is_empty() || !expected_files.is_empty() {
        return Err(INVALID);
    }
    make_tree(stage, &directories)?;
    let mut total = 0;
    for file in &manifest.files {
        copy(&data, stage, &file.path, &mut total, Some(file))?;
    }
    stage.sync()?;
    Ok(
        json!({"path":source.path,"createdAt":manifest.created_at,"files":manifest.files.len(),"bytes":total}),
    )
}
