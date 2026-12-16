use super::{Document, Entry, Error, Paths, Result, Save, check_active, invalid};
use flyenv_core::files;
use flyenv_platform::command::command_output;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, OpenOptions},
    io::{ErrorKind, Read},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Component, Path},
    process::Command,
    time::Duration,
};
const LIMIT: u64 = 8 * 1024 * 1024;

pub(super) fn allowed(paths: &Paths, path: &Path) -> bool {
    path.is_absolute()
        && !path.components().any(|v| v == Component::ParentDir)
        && (path.starts_with(&paths.home) || (!paths.fixture && path.starts_with(&paths.config)))
}
fn directory(path: &Path) -> bool {
    path.is_dir() && path.canonicalize().is_ok_and(|v| v == path)
}

pub(super) fn prepare(paths: &Paths) -> Result<bool> {
    let root = paths.config.join("skills");
    if !allowed(paths, &root) {
        return Err(invalid());
    }
    let ancestor = root
        .ancestors()
        .find(|p| p.symlink_metadata().is_ok())
        .ok_or_else(invalid)?;
    if !directory(ancestor) {
        return Err(invalid());
    }
    check_active()?;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&root)?;
    if !directory(&root) {
        return Err(invalid());
    }
    Ok(true)
}

pub(super) fn finder(paths: &Paths, path: &Path, reveal: bool) -> Result<bool> {
    if !allowed(paths, path) {
        return Err(invalid());
    }
    let mut open = if paths.fixture {
        let recorder = paths.home.join("record");
        if !recorder.is_file() || recorder.canonicalize()? != recorder {
            return Err(invalid());
        }
        let mut command = Command::new(recorder);
        command
            .current_dir(&paths.home)
            .env_clear()
            .env("HOME", &paths.home);
        command
    } else {
        Command::new("/usr/bin/open")
    };
    if reveal {
        files::checked_private_file(path, path.parent().ok_or_else(invalid)?)?;
        open.arg("-R");
    } else if !directory(path) {
        return Err(invalid());
    }
    check_active()?;
    let timeout = Duration::from_secs(8);
    let output = if paths.fixture {
        flyenv_platform::command::isolated_output(open.arg(path), timeout, || Ok(()))?
    } else {
        command_output(open.arg(path), timeout)?
    };
    if !output.status.success() {
        return Err(invalid());
    }
    Ok(true)
}

pub(super) fn antigravity(paths: &Paths) -> Result<Vec<Entry>> {
    let mut entries = vec![];
    for builtin in [false, true] {
        let root = paths
            .config
            .join(if builtin { "builtin/skills" } else { "skills" });
        if !allowed(paths, &root) || !directory(&root) {
            continue;
        }
        let Ok(items) = fs::read_dir(root) else {
            continue;
        };
        let mut items: Vec<_> = items.flatten().collect();
        items.sort_by_key(|item| item.file_name());
        for item in items {
            check_active()?;
            let Ok(name) = item.file_name().into_string() else {
                continue;
            };
            let Ok(kind) = item.file_type() else {
                continue;
            };
            let mut file = item.path();
            let mut name = if kind.is_dir() {
                file.push("SKILL.md");
                if !file.symlink_metadata().is_ok_and(|m| m.is_file()) {
                    continue;
                }
                name
            } else if kind.is_file() && name.ends_with(".md") {
                name[..name.len() - 3].to_string()
            } else {
                continue;
            };
            let mut description = String::new();
            if let Ok(Some(doc)) = snapshot(&file, false) {
                if kind.is_dir()
                    && let Some(value) = field(&doc.text, "name:")
                {
                    name = value;
                }
                description = field(&doc.text, "description:").unwrap_or_default();
            }
            entries.push(Entry {
                name,
                description,
                path: Some(file),
                builtin,
            });
        }
    }
    Ok(entries)
}

fn field(text: &str, key: &str) -> Option<String> {
    let start = text.to_ascii_lowercase().find(key)? + key.len();
    let value = text[start..].trim_start().lines().next()?.trim();
    let value = value.strip_prefix(['\'', '"']).unwrap_or(value);
    Some(value.strip_suffix(['\'', '"']).unwrap_or(value).to_owned())
}

struct Snapshot {
    text: String,
    hash: String,
    identity: String,
    writable: bool,
}
impl Snapshot {
    fn revision(&self) -> String {
        format!("{}:{}", self.identity, self.hash)
    }
}
fn snapshot(path: &Path, edit: bool) -> Result<Option<Snapshot>> {
    let flags = libc::O_NOFOLLOW_ANY | libc::O_NONBLOCK;
    let file = match OpenOptions::new().read(true).custom_flags(flags).open(path) {
        Ok(file) => file,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(invalid()),
    };
    let meta = file.metadata()?;
    if !meta.is_file() || meta.nlink() != 1 || meta.len() > LIMIT {
        return Err(invalid());
    }
    let mut bytes = vec![];
    file.take(LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > LIMIT {
        return Err(invalid());
    }
    let text = std::str::from_utf8(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes))
        .map_err(|_| invalid())?
        .to_owned();
    Ok(Some(Snapshot {
        text,
        hash: format!("{:x}", Sha256::digest(&bytes)),
        identity: files::file_id(&meta)?,
        writable: edit
            && !meta.permissions().readonly()
            && OpenOptions::new()
                .write(true)
                .custom_flags(flags)
                .open(path)
                .is_ok(),
    }))
}

pub(super) fn read(entry: &Entry) -> Result<Document> {
    if let Some(file) = &entry.path
        && let Some(doc) = snapshot(file, !entry.builtin)?
    {
        return Ok(Document {
            revision: doc.revision(),
            text: doc.text,
            editable: doc.writable,
            missing: false,
        });
    }
    Ok(Document {
        missing: true,
        ..Default::default()
    })
}

pub(super) fn save(entry: &Entry, request: &Save) -> Result<String> {
    if entry.builtin || request.text.len() as u64 > LIMIT {
        return Err(invalid());
    }
    let path = entry.path.as_deref().ok_or_else(invalid)?;
    let doc = snapshot(path, true)?.ok_or_else(invalid)?;
    if !doc.writable {
        return Err(invalid());
    }
    if doc.revision() != request.revision {
        return Err(Error::new("conflict", "Skill changed on disk."));
    }
    if doc.text == request.text {
        return Ok(doc.revision());
    }
    check_active()?;
    let saved = files::save_private_config_bound(
        path,
        path.parent().ok_or_else(invalid)?,
        &request.text,
        &doc.hash,
        &doc.identity,
    )?;
    Ok(format!(
        "{}:{}",
        files::file_id(&path.symlink_metadata()?)?,
        saved.revision
    ))
}
