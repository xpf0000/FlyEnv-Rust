//! User-side preparation. No registry or elevation needed.
use super::priority;
use flyenv_shared::{Error, Result};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) fn conflict() -> Error {
    Error::new(
        "conflict",
        "The command environment changed. Refresh the installation list.",
    )
}
pub(super) fn utf8(path: &Path) -> Result<String> {
    path.to_str()
        .map(priority::plain)
        .ok_or_else(|| Error::new("path", "Invalid Windows path"))
}

pub(super) fn directory(root: &Path, name: &str, create: bool) -> Result<Option<PathBuf>> {
    fn reparse(meta: &fs::Metadata) -> bool {
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            meta.file_attributes() & 0x400 != 0
        }
        #[cfg(not(windows))]
        {
            meta.is_symlink()
        }
    }
    let path = root.join(name);
    if !path.try_exists()? && create {
        fs::create_dir(&path)?;
    }
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Ok(meta)
            if meta.is_dir()
                && !reparse(&meta)
                && path.canonicalize()? == root.canonicalize()?.join(name) =>
        {
            Ok(Some(path))
        }
        _ => Err(Error::new(
            "ownership",
            "The FlyEnv command directory is not a private directory",
        )),
    }
}
