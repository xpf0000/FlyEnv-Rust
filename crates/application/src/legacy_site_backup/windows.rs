//! A native JSON selection and its three fixed kinds of companions are
//! ordinary external files. They never give administrative file access.
use super::{Error, MAX_JSON, Path, Result, invalid, over_limit};
use flyenv_platform::windows_private;
use std::io::Read;

impl crate::AppContext {
    /// Called with the path produced by the Windows file picker, not a path
    /// supplied to the bridge. Only the preview token survives dispatch.
    pub fn preview_site_backup(&self, path: &Path) -> Result<String> {
        self.site_backup_selection.with_selected(path, |ticket| {
            self.request(
                "hosts.ext.previewLegacySites",
                &serde_json::json!({"path":ticket}).to_string(),
            )
        })
    }
}

fn external_parent(root: &Path, file: &Path) -> Result<std::path::PathBuf> {
    let parent = file
        .parent()
        .filter(|dir| dir.is_absolute())
        .ok_or_else(invalid)?;
    let actual = parent.canonicalize()?;
    let normalized = |path: &Path| path.to_str().map(str::to_lowercase).ok_or_else(invalid);
    if Path::new(&normalized(&actual)?).starts_with(normalized(&root.canonicalize()?)?) {
        return Err(Error::new(
            "ownership",
            "Choose a backup outside the application data directory",
        ));
    }
    Ok(actual)
}

pub(super) fn check_destination(root: &Path, file: &Path) -> Result<()> {
    external_parent(root, file)?;
    match windows_private::selected_stamp(file) {
        Ok(_) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

pub(super) fn read_copy(root: &Path, path: &Path) -> Result<String> {
    read_selected(root, path, MAX_JSON as u64, over_limit)
}

pub(super) fn read_companion(root: &Path, path: &Path) -> Result<String> {
    read_selected(root, path, flyenv_core::files::MAX_CONFIG, || {
        Error::new("size", "Site companion files exceed 8 MiB")
    })
}

fn read_selected(root: &Path, path: &Path, limit: u64, too_large: fn() -> Error) -> Result<String> {
    let parent = external_parent(root, path)?;
    let source = parent.join(path.file_name().ok_or_else(invalid)?);
    // Host/Index.vue checks metadata first, even when data access is denied.
    let before = windows_private::selected_stamp(&source)?;
    if before.1 > limit {
        return Err(too_large());
    }
    let directory = windows_private::directory_index(&parent)?;
    let file = windows_private::open(&source, false)?;
    let changed = || Error::new("importConflict", "Site backup changed during import");
    if before != windows_private::file_stamp(&file)? {
        return Err(changed());
    }
    let mut text = String::new();
    (&file).take(limit + 1).read_to_string(&mut text)?;
    if text.len() as u64 != before.1
        || before != windows_private::selected_stamp(&source)?
        || external_parent(root, path)? != parent
        || directory != windows_private::directory_index(&parent)?
    {
        return Err(changed());
    }
    Ok(text)
}
