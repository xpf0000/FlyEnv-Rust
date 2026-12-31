//! The desktop shares Electron's user.json. Never expose the whole document
//! over the bridge. Consumers read and edit only the keys they own.
#[cfg(any(unix, windows))]
mod server;
#[cfg(any(unix, windows))]
pub use server::{
    desktop_default, prepare_server_root, read_server_config, save_server_config,
    server_config_path, server_directory, server_file_root,
};

use crate::files;
use flyenv_platform::paths::is_desktop_profile;
use flyenv_platform::paths::{ServerPaths, check_profile, desktop_profile};
use flyenv_shared::{Error, Result, lock};
use serde_json::{Value, json};
#[cfg(unix)]
use std::{fs, io::Write};
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

/// A remembered path may be shown in a picker without authorizing its use.
#[cfg(unix)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DirectoryUse {
    Display,
    Access,
}

const FILE: &str = "user.json";
static EDIT: Mutex<()> = Mutex::new(());

fn invalid() -> Error {
    Error::new("preferences", "Invalid FlyEnv user configuration")
}

// User settings live beside Chromium sessionData. On an installed
// Windows desktop the privilege broker's private root is intentionally separate.
fn profile(root: &Path) -> Result<Option<PathBuf>> {
    if !is_desktop_profile(root) {
        return Ok(None);
    }
    let source = desktop_profile().map_err(|_| invalid())?;
    check_profile(source)?;
    #[cfg(windows)]
    {
        // Do not initialize missing roaming data from a local installation.
        if !source.try_exists()? {
            return Ok(None);
        }
        return Ok(Some(source.canonicalize()?));
    }
    #[cfg(not(windows))]
    Ok(Some(source.to_owned()))
}

struct Document {
    revision: files::windows::Revision,
    data: Value,
}

fn load(root: &Path) -> Result<Option<Document>> {
    let path = root.join(FILE);
    if !path.is_symlink() && !path.try_exists()? {
        return Ok(None);
    }
    // This reader binds an opened file and its on-disk identity on both
    // Unix and Windows. Only ordinary read access is ever requested.
    let original = files::windows::read(&path, root)?;
    let revision = files::windows::Revision::from_read(&original)?;
    let data: Value =
        serde_json::from_str(&files::config_text(&original.bytes)?).map_err(|_| invalid())?;
    if !data.is_object() {
        return Err(invalid());
    }
    Ok(Some(Document { revision, data }))
}

/// A real user.json wins over split settings. An unreadable source is not
/// permission to initialize different defaults.
pub fn supports(root: &Path) -> bool {
    let source = match profile(root) {
        Ok(None) => return false,
        Err(_) => return true,
        Ok(Some(dir)) => dir,
    };
    let file = source.join(FILE);
    file.is_symlink()
        || file.try_exists().unwrap_or(true)
        || (cfg!(unix)
            && !root.join("settings.json").exists()
            && !root.join("module-visibility.json").exists())
}

pub fn snapshot(root: &Path) -> Result<Option<(String, Value)>> {
    let Some(dir) = profile(root)? else {
        return Ok(None);
    };
    Ok(load(&dir)?.map(|doc| (doc.revision.revision(FILE), doc.data)))
}
pub fn read(root: &Path) -> Result<Option<Value>> {
    Ok(snapshot(root)?.map(|(_, data)| data))
}
pub fn revision(root: &Path) -> Result<Option<String>> {
    Ok(snapshot(root)?.map(|(stamp, _)| stamp))
}

/// Edit one nested property without discarding neighbors or treating a
/// malformed container as an empty object.
pub fn set(data: &mut Value, keys: &[&str], value: Value) -> Result<()> {
    let (last, parents) = keys.split_last().ok_or_else(invalid)?;
    let mut target = data;
    for key in parents {
        target = target
            .as_object_mut()
            .ok_or_else(invalid)?
            .entry(*key)
            .or_insert_with(|| json!({}));
    }
    target
        .as_object_mut()
        .ok_or_else(invalid)?
        .insert((*last).to_owned(), value);
    Ok(())
}

/// All module writers share one lock and read again inside it. The file
/// writer rechecks the revision before publishing the replacement.
pub fn edit(root: &Path, patch: impl FnOnce(&mut Value) -> Result<()>) -> Result<()> {
    with_revision(root, |data, _| patch(data))
}

pub fn with_revision(
    root: &Path,
    patch: impl FnOnce(&mut Value, Option<&str>) -> Result<()>,
) -> Result<()> {
    let _guard = lock(&EDIT)?;
    let root = profile(root)?.ok_or_else(|| Error::new("permission", "Not the desktop profile"))?;
    let root = root.as_path();
    #[cfg(unix)]
    fs::create_dir_all(root)?;
    if root.canonicalize()? != root {
        return Err(invalid());
    }
    if let Some(Document { revision, mut data }) = load(root)? {
        let before = data.clone();
        patch(&mut data, Some(&revision.revision(FILE)))?;
        if data != before {
            let text = serde_json::to_string_pretty(&data).map_err(|_| invalid())?;
            files::windows::save_desktop(&root.join(FILE), root, &text, &revision)?;
        }
    } else {
        #[cfg(not(unix))]
        return Err(Error::new(
            "conflict",
            "FlyEnv settings changed. Reload before saving.",
        ));
        #[cfg(unix)]
        {
            // ConfigManager expects setup.redis on first open and determines
            // onboarding from file existence before the first preference write.
            let mut data = json!({"moduleOnboardingVersion":0,"setup":{
            "common":{"showItem":{}},"redis":{"dirs":[]},"editorConfig":{"theme":"vs-dark","fontSize":16,"lineHeight":2}
        },"server":{}});
            patch(&mut data, None)?;
            let text = serde_json::to_vec_pretty(&data).map_err(|_| invalid())?;
            files::create_private_file(
                root,
                FILE,
                || Ok(()),
                |f| {
                    f.write_all(&text)?;
                    f.sync_all()?;
                    Ok(())
                },
            )?;
        }
    }
    Ok(())
}

/// An absent mapping is a genuine default only after the original storage
/// was checked. Until then a new database could hide a disconnected volume.
fn check_conversion(storage: &Path, keys: &[&str]) -> Result<()> {
    let state = storage.join("state.json");
    let deferred = || Error::new("desktopStorage", "Unable to read the existing FlyEnv store");
    if !state.is_symlink() && !state.try_exists()? {
        if !storage.try_exists()? {
            let profile = desktop_profile().map_err(|_| deferred())?;
            for name in [
                "IndexedDB/file__0.indexeddb.leveldb",
                "Local Storage/leveldb",
            ] {
                let path = profile.join(name);
                if path.is_symlink()
                    || path.parent().is_some_and(Path::is_symlink)
                    || path.try_exists()?
                {
                    return Err(deferred());
                }
            }
            return Ok(());
        }
        return Err(deferred());
    }
    files::checked_private_file(&state, storage)?;
    let report: Value =
        serde_json::from_str(&files::read_config(&state, storage)?.text).map_err(|_| deferred())?;
    if report["version"] != 1 || !report["items"].is_object() {
        return Err(deferred());
    }
    let source = if report["indexedDb"] == "missing" {
        &report["localStorage"]
    } else {
        &report["indexedDb"]
    };
    match source.as_str() {
        Some("complete" | "missing") => Ok(()),
        Some("partial") if keys.iter().all(|key| report["items"][*key] != "failed") => Ok(()),
        Some("busy") => Err(Error::new(
            "storageInUse",
            "The original FlyEnv data is in use. Quit it and reopen FlyEnv.",
        )),
        _ => Err(deferred()),
    }
}

/// Private records converted by the desktop before module construction. The
/// caller supplies a static key from its own renderer, never a bridge path.
pub fn desktop_record(module: &Path, key: &'static str) -> Result<Option<Value>> {
    desktop_record_for(module, key, &[key])
}

pub fn desktop_record_for(
    module: &Path,
    key: &'static str,
    source_keys: &[&str],
) -> Result<Option<Value>> {
    let Some(profile) = module.parent().filter(|p| is_desktop_profile(p)) else {
        return Ok(None);
    };
    if !key.starts_with("flyenv-") || !key.bytes().all(|v| v.is_ascii_alphanumeric() || v == b'-') {
        return Err(invalid());
    }
    let storage = profile.join("desktop-storage");
    if storage.is_symlink() {
        return Err(invalid());
    }
    let path = storage.join(format!("{key}.json"));
    if !path.is_symlink() && !path.try_exists()? {
        check_conversion(&storage, source_keys)?;
        return Ok(None);
    }
    files::checked_private_file(&path, &storage)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if path.metadata()?.permissions().mode() & 0o077 != 0 {
            return Err(invalid());
        }
    }
    #[cfg(windows)]
    flyenv_platform::windows_private::open(&path, false)?;
    let doc = files::read_config(&path, &storage)?;
    serde_json::from_str(&doc.text)
        .map(Some)
        .map_err(|_| invalid())
}

/// A remembered path can be displayed. It is not an authorization to use an
/// external directory or a substitute for the module's native receipt.
pub fn desktop_directory(
    module: &Path,
    key: &'static str,
    bin: &Path,
    default_relative: impl AsRef<Path>,
    native_default: bool,
) -> Result<Option<std::path::PathBuf>> {
    let Some(profile) = module.parent() else {
        return Ok(None);
    };
    if !is_desktop_profile(profile) {
        return Ok(None);
    }
    if let Some(saved) = desktop_record(module, key)? {
        let bin = bin.to_str().ok_or_else(invalid)?;
        let records = saved.as_object().ok_or_else(invalid)?;
        #[cfg(windows)]
        let mapped = records.get(bin).or_else(|| {
            let path = flyenv_platform::discovery::windows::external_path(bin);
            records
                .get(&path)
                .or_else(|| records.get(&path.replace('\\', "/")))
        });
        #[cfg(not(windows))]
        let mapped = records.get(bin);
        if let Some(path) = mapped
            && path != ""
            && !path.is_null()
        {
            let dir = path
                .as_str()
                .map(Path::new)
                .filter(|p| p.is_absolute())
                .ok_or_else(invalid)?;
            return Ok(Some(dir.to_owned()));
        }
    }
    // An explicit bin mapping takes precedence over another installation's
    // shared default. An existing bin choice is checked by the owner first.
    if native_default {
        return Ok(None);
    }
    // The renderer doesn't write a mapping until the user chooses a path.
    // Detect the old default without creating it or following it for writes.
    let relative = default_relative.as_ref();
    if relative
        .components()
        .any(|p| !matches!(p, std::path::Component::Normal(_)))
    {
        return Err(invalid());
    }
    let default = ServerPaths::current()?.server.join(relative);
    Ok((default.is_symlink() || default.try_exists()?).then_some(default))
}
