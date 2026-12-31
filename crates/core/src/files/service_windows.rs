//! Windows files for foreground services. Recheck the selected file index,
//! not creation time, including when a writer has the log open.
use crate::files::{self, windows};
use flyenv_module_api::files::{ConfigFile, LogChunk};
use flyenv_platform::{paths::check_profile, windows_private};
use flyenv_shared::{Error, Result};
use std::{
    fs::File,
    path::{Path, PathBuf},
};

pub use crate::files::{
    import_config,
    windows::{clear as clear_module_log, log as read_log},
};

pub fn checked_private_file(path: &Path, root: &Path) -> Result<PathBuf> {
    let parent = path
        .parent()
        .ok_or_else(|| Error::new("path", path.display()))?;
    check_profile(parent)?;
    let checked = files::checked_private_file(path, root)?;
    windows::selected_id(&checked)?;
    Ok(checked)
}

pub fn create_private_file(
    root: &Path,
    name: &str,
    guard: impl Fn() -> Result<()>,
    write: impl FnOnce(&mut File) -> Result<()>,
) -> Result<()> {
    if Path::new(name).file_name() != Some(name.as_ref()) || name.contains(':') {
        return Err(Error::new("path", name));
    }
    check_profile(root)?;
    let owner = windows_private::directory_index(root)?;
    let mut temp = tempfile::Builder::new().make_in(root, windows_private::create)?;
    write(temp.as_file_mut())?;
    temp.as_file().sync_all()?;
    let id = windows_private::file_identity(temp.as_file())?;
    guard()?;
    check_profile(root)?;
    if windows_private::directory_index(root)? != owner {
        return Err(Error::new("ownership", root.display()));
    }
    let target = root.join(name);
    temp.into_temp_path()
        .persist_noclobber(&target)
        .map_err(|e| e.error)?;
    if windows_private::file_identity(&windows_private::open(&target, true)?)? != id {
        return Err(Error::new("ownership", target.display()));
    }
    Ok(())
}

pub fn read_config(path: &Path, root: &Path) -> Result<ConfigFile> {
    checked_private_file(path, root)?;
    let current = windows::read(path, root)?;
    Ok(ConfigFile {
        path: path.to_owned(),
        text: files::config_text(&current.bytes)?,
        revision: current.revision("service"),
    })
}

pub fn save_private_config(
    path: &Path,
    root: &Path,
    text: &str,
    revision: &str,
) -> Result<ConfigFile> {
    checked_private_file(path, root)?;
    let current = windows::read(path, root)?;
    if current.revision("service") != revision {
        return Err(Error::new(
            "conflict",
            "Configuration changed on disk; reload before saving",
        ));
    }
    let before = windows::Revision::from_read(&current)?;
    let saved = windows::save_desktop(path, root, text, &before)?;
    let doc = read_config(path, root).map_err(|e| Error::new("savedRefresh", e))?;
    if doc.revision != saved.revision("service") {
        return Err(Error::new(
            "savedRefresh",
            "Configuration changed after publication",
        ));
    }
    Ok(doc)
}

pub fn append_log_handle(path: &Path, root: &Path) -> Result<File> {
    checked_private_file(path, root)?;
    let file = files::append_log_handle(path, root)?;
    if windows_private::file_identity(&file)? != windows::selected_id(path)? {
        return Err(Error::new("conflict", "Log file was replaced"));
    }
    Ok(file)
}

pub fn append_log_line(path: &Path, root: &Path, line: &str) -> Result<()> {
    use std::io::{Read, Seek, SeekFrom, Write};
    let mut file = append_log_handle(path, root)?;
    let mut end = [b'\n'];
    if file.metadata()?.len() > 0 {
        file.seek(SeekFrom::End(-1))?;
        file.read_exact(&mut end)?;
    }
    let sep = if end[0] == b'\n' { "" } else { "\n" };
    file.write_all(format!("{sep}{line}\n").as_bytes())?;
    Ok(())
}

pub fn clear_log(path: &Path, root: &Path, kind: &str) -> Result<LogChunk> {
    clear_module_log(path, root, kind, None)
}
