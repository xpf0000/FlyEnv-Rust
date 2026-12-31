//! A renderer directory preference changes service data, not the location
//! of its server settings. Bind only each module's own fixed file names.
use super::{Path, PathBuf, Result, ServerPaths, check_profile, invalid, is_desktop_profile};
use crate::service_files as files;
use flyenv_module_api::files::ConfigFile;
use flyenv_shared::Error;
use std::io::Write;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

fn server_dir(module: &Path) -> Result<Option<PathBuf>> {
    if !module.parent().is_some_and(is_desktop_profile) {
        return Ok(None);
    }
    let name = module.file_name().ok_or_else(invalid)?;
    let paths = ServerPaths::for_service_profile(module.parent().ok_or_else(invalid)?)?
        .ok_or_else(unavailable)?;
    Ok(Some(paths.server.join(name)))
}

/// An exact existing legacy default is still subject to the picker's
/// normal identity, permission and format checks. This exception allows
/// Linux RunPath == userData without allowing arbitrary profile paths.
pub fn desktop_default(module: &Path, path: &Path, name: &str) -> Result<bool> {
    let Some(dir) = server_dir(module)? else {
        return Ok(false);
    };
    if Path::new(name).file_name() != Some(name.as_ref()) || dir.join(name) != path {
        return Ok(false);
    }
    check_profile(path)?;
    let meta = path.symlink_metadata()?;
    #[cfg(unix)]
    let valid = meta.uid() == module.metadata()?.uid() && meta.mode() & 0o022 == 0;
    #[cfg(windows)]
    let valid = flyenv_platform::windows_private::directory_index(path).is_ok();
    Ok(meta.is_dir() && path.canonicalize()? == path && valid)
}

fn unavailable() -> Error {
    Error::new(
        "ownership",
        "The original FlyEnv server configuration is unavailable or changed",
    )
}

/// Modules with an original server-directory layout may use it for a fresh
/// desktop install too. Keep a previously bound private configuration and its
/// logs together. Looking up a file list must not create the server directory.
pub fn server_file_root(module: &Path, primary: &str) -> Result<PathBuf> {
    let live = server_config_path(module, primary)?;
    if live.starts_with(module) && (live.is_symlink() || live.try_exists()?) {
        return Ok(module.to_owned());
    }
    server_directory(module)
}

/// The original service directory for modules with multiple primary files,
/// or the private module directory for an isolated profile. Does not create it.
/// File owners must still validate the specific files and retain existing bindings.
pub fn server_directory(module: &Path) -> Result<PathBuf> {
    let Some(dir) = server_dir(module)? else {
        return Ok(module.to_owned());
    };
    check_profile(&dir)?;
    if dir.try_exists()? {
        #[cfg(unix)]
        let valid = {
            let metadata = dir.symlink_metadata()?;
            metadata.uid() == module.metadata()?.uid() && metadata.mode() & 0o022 == 0
        };
        #[cfg(windows)]
        let valid = flyenv_platform::windows_private::directory_index(&dir).is_ok();
        if dir.canonicalize()? != dir || !valid {
            return Err(unavailable());
        }
    }
    Ok(dir)
}

pub fn prepare_server_root(module: &Path, primary: &str) -> Result<PathBuf> {
    let dir = server_file_root(module, primary)?;
    std::fs::create_dir_all(&dir)?;
    if server_file_root(module, primary)? != dir {
        return Err(unavailable());
    }
    Ok(dir)
}

/// Only an existing original file can select the shared location. Record
/// its containing directory's identity, never any configuration contents.
/// An offline volume must not be mistaken for a fresh install on restart.
pub fn server_config_path(module: &Path, name: &str) -> Result<PathBuf> {
    if Path::new(name).file_name() != Some(name.as_ref()) {
        return Err(invalid());
    }
    let native = module.join(name);
    let Some(dir) = server_dir(module)? else {
        return Ok(native);
    };
    let path = dir.join(name);
    let marker = format!("desktop-{name}.source");
    let receipt = module.join(&marker);
    let bound = receipt.is_symlink() || receipt.try_exists()?;
    if !bound && (native.is_symlink() || native.try_exists()?) {
        return Ok(native);
    }
    check_profile(&dir)?;
    if !bound && !path.is_symlink() && !path.try_exists()? {
        return Ok(native);
    }
    files::checked_private_file(&path, &dir)?;
    #[cfg(windows)]
    let identity = flyenv_platform::windows_private::selected_directory_id(&dir)?;
    #[cfg(unix)]
    let identity = {
        let parent = dir.symlink_metadata()?;
        let source = path.symlink_metadata()?;
        let uid = module.metadata()?.uid();
        if dir.canonicalize()? != dir
            || parent.uid() != uid
            || source.uid() != uid
            || parent.mode() & 0o022 != 0
            || source.mode() & 0o022 != 0
        {
            return Err(unavailable());
        }
        files::file_id(&parent)?
    };
    if bound {
        files::checked_private_file(&receipt, module)?;
        if files::read_config(&receipt, module)?.text != identity
            || native.is_symlink()
            || native.try_exists()?
        {
            return Err(unavailable());
        }
    } else {
        files::create_private_file(
            module,
            &marker,
            || Ok(()),
            |file| {
                file.write_all(identity.as_bytes())?;
                file.sync_all()?;
                Ok(())
            },
        )?;
    }
    Ok(path)
}

pub fn read_server_config(module: &Path, name: &str) -> Result<ConfigFile> {
    let path = server_config_path(module, name)?;
    let root = path.parent().ok_or_else(invalid)?;
    files::checked_private_file(&path, root)?;
    files::read_config(&path, root)
}

pub fn save_server_config(
    module: &Path,
    path: &Path,
    text: &str,
    revision: &str,
) -> Result<ConfigFile> {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(invalid)?;
    if server_config_path(module, name)? != path {
        return Err(unavailable());
    }
    let root = path.parent().ok_or_else(invalid)?;
    if root == module {
        return files::save_private_config(path, root, text, revision);
    }
    #[cfg(unix)]
    {
        let id = files::file_id(&path.symlink_metadata()?)?;
        files::save_confidential_config_bound(path, root, text, revision, &id)
    }
    #[cfg(windows)]
    files::save_private_config(path, root, text, revision)
}
