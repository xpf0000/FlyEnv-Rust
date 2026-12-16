//! Kimi/Logs.vue lists the direct *.log files in the active Kimi profile.
use super::{AiCli, Paths};
use flyenv_core::files;
use flyenv_module_api::{
    files::{LogChunk, LogCursor},
    module::LogProvider,
};
use flyenv_shared::{Error, Result};
use std::{fs, io::ErrorKind, os::unix::fs::MetadataExt, path::PathBuf};

fn directory(paths: &Paths) -> Result<PathBuf> {
    let folder = paths.data.join("logs");
    if folder.try_exists()? && folder.canonicalize()? != folder {
        return Err(Error::new("ownership", "Unexpected log directory"));
    }
    Ok(folder)
}
pub(super) fn list(paths: &Paths) -> Result<Vec<String>> {
    let folder = directory(paths)?;
    let entries = match fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(e.into()),
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if name.ends_with(".log")
            && !name.chars().any(char::is_control)
            && entry.file_type()?.is_file()
            && entry.metadata()?.nlink() == 1
        {
            names.push(name)
        }
    }
    names.sort();
    Ok(names)
}
pub(super) fn target(paths: &Paths, kind: &str) -> Result<(PathBuf, PathBuf)> {
    if !list(paths)?.iter().any(|name| name == kind) {
        return Err(Error::new("selection", "Choose a listed log file"));
    }
    let root = directory(paths)?;
    Ok((root.join(kind), root))
}
impl LogProvider for AiCli {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let (file, root) = target(&self.paths()?, kind)?;
        files::read_log(&file, &root, kind, cursor)
    }
    fn clear(&self, _kind: &str) -> Result<LogChunk> {
        Err(Error::new(
            "confirmation",
            "Confirm the selected Kimi log before clearing",
        ))
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let (file, root) = target(&self.paths()?, kind)?;
        files::clear_module_log(&file, &root, kind, Some(id))
    }
}

#[test]
fn only_exact_direct_log_entries_can_be_read_or_cleared() -> Result<()> {
    let home = tempfile::tempdir()?;
    let paths = Paths::fixture(super::Client::Kimi, home.path().canonicalize()?)?;
    assert!(list(&paths)?.is_empty());
    let root = directory(&paths)?;
    fs::create_dir_all(root.join("nested.log"))?;
    fs::write(root.join("test.log"), "test")?;
    fs::write(root.join("ignore"), "sample")?;
    std::os::unix::fs::symlink(root.join("ignore"), root.join("alias.log"))?;
    assert_eq!(list(&paths)?, ["test.log"]);
    assert!(target(&paths, "../ignore").is_err());
    let (file, root) = target(&paths, "test.log")?;
    let initial = files::read_log(&file, &root, "test.log", None)?;
    let id = initial.cursor.unwrap().id;
    fs::rename(&file, root.join("old.log"))?;
    fs::write(&file, "new")?;
    assert!(files::clear_module_log(&file, &root, "test.log", Some(&id)).is_err());
    assert_eq!(fs::read_to_string(&file)?, "new");
    Ok(())
}
