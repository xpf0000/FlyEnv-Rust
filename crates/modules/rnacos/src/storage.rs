//! Verify the shared Raft store before retiring an active version or reopening it.
use super::*;
use flyenv_core::files;
use std::{
    io::{Read, Write},
    os::unix::fs::MetadataExt,
};

fn invalid() -> Error {
    Error::new(
        "ownership",
        "R-Nacos data identity or Raft files changed. Restore the original data before restarting.",
    )
}
fn identity(path: &Path) -> Result<String> {
    let m = fs::symlink_metadata(path)?;
    if m.is_symlink() || (!m.is_dir() && (!m.is_file() || m.nlink() != 1)) {
        return Err(invalid());
    }
    Ok(format!("{}:{}", m.dev(), m.ino()))
}
fn inspect(data: &Path) -> Result<String> {
    let index = data.join("index");
    let id = format!("{} {}", identity(data)?, identity(&index)?);
    let mut head = [0u8; 10];
    fs::File::open(&index)?.read_exact(&mut head)?;
    if head == [0; 10] {
        return Err(invalid());
    }
    let mut has_log = false;
    let mut dirs = vec![data.to_owned()];
    while let Some(dir) = dirs.pop() {
        for e in fs::read_dir(&dir)? {
            flyenv_platform::command::check_active()?;
            let e = e?;
            let p = e.path();
            identity(&p)?;
            if e.file_type()?.is_dir() {
                dirs.push(p);
                continue;
            }
            if dir == data
                && e.file_name()
                    .to_str()
                    .and_then(|n| n.strip_prefix("log_"))
                    .is_some_and(|v| v.parse::<u64>().is_ok())
            {
                let mut prefix = [0; 4];
                fs::File::open(&p)?.read_exact(&mut prefix)?;
                if prefix == [0; 4] {
                    return Err(invalid());
                }
                has_log = true;
            }
        }
    }
    if !has_log {
        return Err(invalid());
    }
    Ok(id)
}
impl RnacosModule {
    pub(super) fn check_directory(&self) -> Result<PathBuf> {
        let marker = self.owner.path.join("data.identity");
        let data = self.owner.path.join("data");
        if marker.is_symlink() || marker.try_exists()? {
            files::checked_private_file(&marker, &self.owner.path)?;
            if fs::read_to_string(&marker)? != inspect(&data)? {
                return Err(invalid());
            }
        } else {
            self.owner.create_subdirectory(Path::new("data"))?;
            if fs::read_dir(&data)?.next().is_some() {
                return Err(invalid());
            }
        }
        Ok(data)
    }
    pub(super) fn remember_data(&self, data: &Path) -> Result<()> {
        let marker = self.owner.path.join("data.identity");
        if marker.is_symlink() || marker.try_exists()? {
            self.check_directory()?;
            return Ok(());
        }
        let mut record = tempfile::NamedTempFile::new_in(&self.owner.path)?;
        record.write_all(inspect(data)?.as_bytes())?;
        record.persist_noclobber(marker).map_err(|e| e.error)?;
        Ok(())
    }
}
