use super::MARKER;
use crate::service_files::create_private_file;
use flyenv_platform::windows_private::{self, PendingRemoval};
use flyenv_shared::{Error, Result};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

pub struct ReleaseClaim {
    path: PathBuf,
    directory: (u64, u64),
    id: String,
    marker: PendingRemoval,
}

impl ReleaseClaim {
    pub fn create(directory: &Path, release: &str) -> Result<Self> {
        let index = windows_private::directory_index(directory)?;
        let path = directory.join(MARKER);
        let mut id = String::new();
        create_private_file(
            directory,
            MARKER,
            || Ok(()),
            |file| {
                id = windows_private::file_identity(file)?;
                writeln!(file, "{release}")?;
                Ok(())
            },
        )?;
        // Deny replacement and writing while binding the cleanup receipt.
        let mut held = windows_private::open(&path, true)?;
        let mut contents = String::new();
        (&mut held).take(128).read_to_string(&mut contents)?;
        if windows_private::file_identity(&held)? != id
            || contents != format!("{release}\n")
            || windows_private::directory_index(directory)? != index
        {
            return Err(Error::new("ownership", path.display()));
        }
        let marker = PendingRemoval::capture(&path)?;
        Ok(Self {
            path,
            directory: index,
            id,
            marker,
        })
    }
    pub fn relinquish(self) -> Result<()> {
        let Some(parent) = self.path.parent() else {
            return Ok(());
        };
        if parent.canonicalize().ok().as_deref() != Some(parent)
            || windows_private::directory_index(parent).ok() != Some(self.directory)
            || windows_private::open(&self.path, true)
                .and_then(|f| windows_private::file_identity(&f))
                .ok()
                .as_ref()
                != Some(&self.id)
        {
            return Ok(());
        }
        for entry in fs::read_dir(parent)? {
            if entry?.file_name() != MARKER {
                return Ok(());
            }
        }
        // Acquire by handle again and compare file index and digest under
        // exclusive write/delete sharing. A changed marker belongs to the user.
        match PendingRemoval::remove(vec![self.marker]) {
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied
                ) =>
            {
                Ok(())
            }
            result => Ok(result?),
        }
    }
}
