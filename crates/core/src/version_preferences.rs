//! Private version-list preferences shared by modules which require a verified selection.
use crate::files::checked_private_file;
use flyenv_module_api::preferences::VersionPreferences;
use flyenv_shared::{Error, Result, preferences};
use std::path::Path;

const FILE: &str = "preferences.json";

pub fn read(root: &Path) -> Result<VersionPreferences> {
    if root.canonicalize()? != root {
        return Err(Error::new("ownership", root.display()));
    }
    let path = root.join(FILE);
    if path.is_symlink() || path.try_exists()? {
        checked_private_file(&path, root)?;
    }
    preferences::read(root, FILE).map_err(|error| Error::new("preferences", error))
}

/// Call under the owning module's write lock. A missing installation can retain its
/// note and existing preference, but only a current verified row can become a new selection.
pub fn save(
    root: &Path,
    value: VersionPreferences,
    verified: impl FnOnce(&Path) -> Result<bool>,
) -> Result<VersionPreferences> {
    if value.dirs.iter().any(|dir| !dir.is_absolute()) {
        return Err(Error::new("preferences", "Scan directory must be absolute"));
    }
    let saved = read(root)?;
    if !value.selected.is_empty()
        && value.selected != saved.selected
        && !verified(Path::new(&value.selected))?
    {
        return Err(Error::new("selection", "Select a scanned executable"));
    }
    preferences::write(root, FILE, value).map_err(|error| Error::new("preferences", error))
}
