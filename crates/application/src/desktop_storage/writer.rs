//! Only create application-owned files under the selected profile. An
//! existing file (including an empty list) is a later Native decision.
use super::{Outcome, reader::invalid};
use flyenv_core::files::{self, windows::Revision};
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use serde_json::Value;
use std::{io::Write, path::Path};

fn encoded(value: &Value) -> Result<Vec<u8>> {
    serde_json::to_vec(value).map_err(|_| invalid())
}
pub(super) fn preserve(root: &Path, name: &str, value: &Value) -> Result<Outcome> {
    publish(root, name, value, None)
}

pub(super) fn create(root: &Path, name: &str, value: &Value) -> Result<Outcome> {
    publish(root, name, value, Some(files::MAX_CONFIG))
}

fn publish(root: &Path, name: &str, value: &Value, limit: Option<u64>) -> Result<Outcome> {
    let path = root.join(name);
    if path.is_symlink() || path.try_exists()? {
        files::checked_private_file(&path, root)?;
        return Ok(Outcome::Existing);
    }
    let bytes = encoded(value)?;
    if limit.is_some_and(|max| bytes.len() as u64 > max) {
        // Never create a Native document larger than its own reader accepts.
        return Err(invalid());
    }
    #[cfg(unix)]
    files::create_private_file(
        root,
        name,
        || Ok(()),
        |f| {
            f.write_all(&bytes)?;
            f.sync_all()?;
            Ok(())
        },
    )?;
    #[cfg(not(unix))]
    {
        if root.canonicalize()? != root || path.parent() != Some(root) {
            return Err(invalid());
        }
        // Portable profiles can inherit a shared parent ACL. Create with
        // the private descriptor before writing any browser data.
        #[cfg(windows)]
        let mut tmp =
            tempfile::Builder::new().make_in(root, flyenv_platform::windows_private::create)?;
        #[cfg(not(windows))]
        let mut tmp = tempfile::NamedTempFile::new_in(root)?;
        tmp.write_all(&bytes)?;
        tmp.as_file().sync_all()?;
        #[cfg(windows)]
        let stamp = flyenv_platform::windows_private::file_identity(tmp.as_file())?;
        // The private Windows handle denies sharing, including renames.
        tmp.into_temp_path()
            .persist_noclobber(&path)
            .map_err(|e| e.error)?;
        #[cfg(windows)]
        {
            use flyenv_platform::windows_private;
            let file = windows_private::open(&path, true)?;
            if windows_private::file_identity(&file)? != stamp {
                return Err(conflict());
            }
        }
    }
    files::checked_private_file(&path, root)?;
    Ok(Outcome::Imported)
}

pub(super) fn read(root: &Path, name: &str) -> Result<Option<(Value, Revision)>> {
    let path = root.join(name);
    if !path.is_symlink() && !path.try_exists()? {
        return Ok(None);
    }
    let file = files::windows::read(&path, root)?;
    let data = serde_json::from_str(&files::config_text(&file.bytes)?).map_err(|_| invalid())?;
    Ok(Some((data, Revision::from_read(&file)?)))
}

pub(super) fn update(
    root: &Path,
    name: &str,
    value: &Value,
    revision: &Revision,
) -> Result<Revision> {
    let text = serde_json::to_string(value).map_err(|_| invalid())?;
    files::windows::save_desktop(&root.join(name), root, &text, revision)
}

pub(super) fn module(root: &Path, module: &str, name: &str, value: &Value) -> Result<Outcome> {
    // Leave the module's own first-run steps and initialized marker to its owner.
    let owner = ManagedDirectory::open(root, module)?;
    create(&owner.path, name, value)
}

/// Merge only independently owned fields in combined files. Never replace an
/// explicitly saved empty field, drop future settings, or overwrite a race.
pub(super) fn missing_fields(root: &Path, name: &str, fields: Value) -> Result<Outcome> {
    let Some((mut saved, revision)) = read(root, name)? else {
        return create(root, name, &fields);
    };
    let target = saved.as_object_mut().ok_or_else(invalid)?;
    let mut inserted = false;
    for (key, value) in fields.as_object().ok_or_else(invalid)? {
        if !target.contains_key(key) {
            target.insert(key.clone(), value.clone());
            inserted = true;
        }
    }
    if !inserted {
        return Ok(Outcome::Existing);
    }
    update(root, name, &saved, &revision)?;
    Ok(Outcome::Imported)
}

pub(super) fn conflict() -> Error {
    Error::new(
        "desktopStorage",
        "The original FlyEnv setting needs verification",
    )
}
