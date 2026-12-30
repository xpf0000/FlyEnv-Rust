//! File snapshots and continuations for registered Windows document owners.
//! Each module chooses its own roles, trusted roots and ordinary retry policy.
//! No path or write content is accepted by a continuation from the renderer.
use super::{
    Error, File, LogChunk, LogCursor, MAX_CONFIG, Path, PathBuf, Read, Result,
    checked_private_file, config_bytes, config_revision, open_private_log, read_log_chunk,
    save_checked_config, truncate_log,
};
#[cfg(windows)]
use flyenv_platform::windows_private;
use std::sync::Arc;

pub type Resume = Box<dyn FnOnce() -> Result<String> + Send>;

pub struct Readback {
    pub id: String,
    pub bytes: Vec<u8>,
}

impl Readback {
    pub fn revision(&self, key: &str) -> String {
        format!("{key}|{}|{}", self.id, config_revision(&self.bytes))
    }
}

#[derive(Clone, Copy)]
pub struct Write<'a> {
    pub id: &'a str,
    pub digest: &'a str,
    pub bytes: &'a [u8],
}

pub type FileAccess<Role> = Arc<
    dyn Fn(&Path, &Path, Role, Option<Write<'_>>, &dyn Fn() -> Option<Resume>) -> Result<Readback>
        + Send
        + Sync,
>;

// A save needs the version that was actually opened. Keep the file identity,
// byte digest and one encoded newline (BOM and EOL), never the file contents.
// The ordinary writer and the broker independently verify both identifiers.
pub struct Revision {
    pub id: String,
    pub digest: String,
    pub newline: Vec<u8>,
}

impl Revision {
    pub fn from_read(read: &Readback) -> Result<Self> {
        Ok(Self {
            id: read.id.clone(),
            digest: config_revision(&read.bytes),
            newline: config_bytes(&read.bytes, "\n")?,
        })
    }

    pub fn revision(&self, kind: &str) -> String {
        format!("{kind}|{}|{}", self.id, self.digest)
    }
}

fn conflict() -> Error {
    Error::new(
        "conflict",
        "The document changed. Reopen it before continuing",
    )
}

#[cfg(windows)]
fn access_error(e: std::io::Error) -> Error {
    // The platform guard uses a synthetic PermissionDenied for redirected
    // files and multiple links. Only a real OS denial qualifies for a retry.
    if e.kind() == std::io::ErrorKind::PermissionDenied && e.raw_os_error().is_none() {
        Error::new("ownership", e)
    } else {
        e.into()
    }
}

pub fn selected_id(path: &Path) -> Result<String> {
    #[cfg(windows)]
    {
        let (stamp, _) = windows_private::selected_stamp(path).map_err(access_error)?;
        Ok(stamp.split_once('.').ok_or_else(conflict)?.0.to_owned())
    }
    #[cfg(not(windows))]
    super::file_id(&path.metadata()?)
}

fn current_id(file: &File, path: &Path) -> Result<String> {
    #[cfg(windows)]
    let id = windows_private::file_identity(file).map_err(access_error)?;
    #[cfg(not(windows))]
    let id = super::file_id(&file.metadata()?)?;
    if selected_id(path)? != id {
        return Err(conflict());
    }
    Ok(id)
}

fn bytes(file: &File) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    file.take(MAX_CONFIG + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_CONFIG {
        return Err(Error::new("size", "Configuration exceeds 8 MiB"));
    }
    Ok(bytes)
}

pub fn read(path: &Path, root: &Path) -> Result<Readback> {
    checked_private_file(path, root)?;
    #[cfg(windows)]
    let file = windows_private::open(path, false).map_err(access_error)?;
    #[cfg(not(windows))]
    let file = File::open(path)?;
    let id = current_id(&file, path)?;
    Ok(Readback {
        id,
        bytes: bytes(&file)?,
    })
}

/// Recheck the same volume and file index before replacing the original.
/// No readback error after publication can trigger another write.
pub fn save(
    path: &Path,
    root: &Path,
    text: &str,
    before: &Revision,
    encoded: &[u8],
) -> Result<Readback> {
    save_as(
        path,
        root,
        text,
        before,
        encoded,
        super::WriteFormat::Editor,
    )
}

/// An existing desktop document can include credentials even when the
/// current edit only changes a theme. Never stage it with a shared ACL.
pub fn save_desktop(path: &Path, root: &Path, text: &str, before: &Revision) -> Result<Revision> {
    let encoded = config_bytes(&before.newline, text)?;
    #[cfg(windows)]
    let format = super::WriteFormat::Confidential;
    #[cfg(not(windows))]
    let format = super::WriteFormat::Editor;
    let published = save_as(path, root, text, before, &encoded, format)?;
    Revision::from_read(&published)
}

fn save_as(
    path: &Path,
    root: &Path,
    text: &str,
    before: &Revision,
    encoded: &[u8],
    format: super::WriteFormat,
) -> Result<Readback> {
    let checked = |path: &Path, root: &Path| {
        let target = checked_private_file(path, root)?;
        if selected_id(&target)? != before.id {
            return Err(conflict());
        }
        Ok(target)
    };
    if config_revision(encoded) == before.digest {
        let current = read(path, root)?;
        if current.id != before.id || current.bytes != encoded {
            return Err(conflict());
        }
        return Ok(current);
    }
    save_checked_config(path, root, text, &before.digest, checked, || Ok(()), format)?;
    let next = read(path, root).map_err(|e| Error::new("readback", e))?;
    if next.bytes != encoded {
        return Err(conflict());
    }
    Ok(next)
}

/// CreateFileW denies sharing on the staging handle. Close it only after
/// the final revision check, then verify both the ACL and the published ID.
#[cfg(windows)]
pub(super) fn replace_confidential(out: tempfile::NamedTempFile, target: &Path) -> Result<()> {
    let id = windows_private::file_identity(out.as_file())?;
    out.into_temp_path().persist(target).map_err(|e| e.error)?;
    let published = windows_private::open(target, true)?;
    if windows_private::file_identity(&published)? != id {
        return Err(conflict());
    }
    Ok(())
}

pub fn log(path: &Path, root: &Path, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
    read_log_chunk(path, root, kind, cursor, false, Some(current_id))
}

pub fn clear(path: &Path, root: &Path, kind: &str, expected: Option<&str>) -> Result<LogChunk> {
    let protected = expected.is_some_and(|id| id.starts_with("protected|"));
    let file = open_private_log(path, root, File::options().write(true).read(protected))?;
    let id = current_id(&file, path)?;
    if let Some(expected) = expected {
        let matches = if protected {
            expected == format!("protected|{id}|{}", config_revision(&bytes(&file)?))
        } else {
            expected == id
        };
        if !matches {
            return Err(conflict());
        }
    }
    truncate_log(file, path, kind, id)
}

/// An ordinary log may still be readable when a write was denied. A prior
/// protected read already returned the verified digest and physical identity.
pub fn clear_evidence(path: &Path, root: &Path, id: &str) -> Result<(String, String)> {
    if let Some(value) = id.strip_prefix("protected|") {
        let (id, digest) = value.split_once('|').ok_or_else(conflict)?;
        return Ok((id.into(), digest.into()));
    }
    let current = read(path, root)?;
    if current.id != id {
        return Err(conflict());
    }
    Ok((current.id, config_revision(&current.bytes)))
}

pub fn protected_log(
    file: Readback,
    path: PathBuf,
    kind: &str,
    cursor: Option<&LogCursor>,
) -> LogChunk {
    let id = file.revision("protected");
    let size = file.bytes.len() as u64;
    let same = cursor.is_some_and(|c| c.kind == kind && c.id == id && c.offset == size);
    let text = if same {
        String::new()
    } else {
        String::from_utf8_lossy(&file.bytes).into_owned()
    };
    let cursor = LogCursor {
        kind: kind.into(),
        id,
        offset: size,
        anchor: config_revision(&file.bytes),
    };
    LogChunk {
        path,
        exists: true,
        reset: !same,
        text,
        cursor: Some(cursor),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn desktop_update_rejects_same_bytes_at_another_identity_and_keeps_its_own_grant() -> Result<()>
    {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        let path = root.join("user.json");
        let original = b"{\r\n  \"preference\": 1\r\n}";
        fs::write(&path, original)?;
        let before = Revision::from_read(&read(&path, &root)?)?;
        fs::rename(&path, root.join("replaced"))?;
        fs::write(&path, original)?;
        let next = "{\n  \"preference\": 2\n}";
        assert!(save_desktop(&path, &root, next, &before).is_err());
        assert_eq!(fs::read(&path)?, original);
        let current = Revision::from_read(&read(&path, &root)?)?;
        let saved = save_desktop(&path, &root, next, &current)?;
        let opened = read(&path, &root)?;
        assert_eq!(opened.id, saved.id);
        assert_eq!(opened.bytes, b"{\r\n  \"preference\": 2\r\n}");
        assert_ne!(current.id, saved.id);
        assert_eq!(config_revision(&opened.bytes), saved.digest);
        #[cfg(windows)]
        {
            let handle = windows_private::open(&path, true)?;
            assert_eq!(windows_private::file_identity(&handle)?, saved.id);
        }
        let same = save_desktop(&path, &root, next, &saved)?;
        assert_eq!(same.id, saved.id);
        assert_eq!(fs::read_dir(&root)?.count(), 2);
        Ok(())
    }

    #[test]
    fn physical_identity_blocks_same_bytes_at_the_same_path_and_secondary_links() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let path = root.join("private.log");
        fs::write(&path, "same").unwrap();
        let opened = read(&path, &root).unwrap();
        let before = Revision::from_read(&opened).unwrap();
        let cursor = log(&path, &root, "drawer", None).unwrap().cursor.unwrap();
        assert_eq!(cursor.id, before.id);
        fs::rename(&path, root.join("old")).unwrap();
        fs::write(&path, "same").unwrap();
        assert!(save(&path, &root, "new", &before, b"new").is_err());
        assert!(clear(&path, &root, "drawer", Some(&cursor.id)).is_err());
        assert!(clear_evidence(&path, &root, &cursor.id).is_err());
        let replacement = log(&path, &root, "drawer", Some(&cursor)).unwrap();
        assert!(replacement.reset);
        let id = replacement.cursor.unwrap().id;
        assert_ne!(cursor.id, id);
        let second = root.join("second");
        fs::hard_link(&path, &second).unwrap();
        assert_eq!(
            log(&path, &root, "drawer", None).unwrap_err().code,
            "ownership"
        );
        assert_eq!(
            clear(&path, &root, "drawer", Some(&id)).unwrap_err().code,
            "ownership"
        );
        assert_eq!(read(&path, &root).err().unwrap().code, "ownership");
        assert_eq!(fs::read(&second).unwrap(), b"same");
    }
    #[test]
    fn a_protected_cursor_still_checks_the_digest_if_ordinary_access_returns() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let path = root.join("private.log");
        fs::write(&path, "original").unwrap();
        let proof = read(&path, &root).unwrap().revision("protected");
        fs::write(&path, "modified").unwrap();
        assert!(clear(&path, &root, "drawer", Some(&proof)).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"modified");
        let fresh = read(&path, &root).unwrap().revision("protected");
        let cleared = clear(&path, &root, "drawer", Some(&fresh)).unwrap();
        assert_eq!(cleared.cursor.unwrap().offset, 0);
        assert_eq!(fs::metadata(&path).unwrap().len(), 0);
    }
}
