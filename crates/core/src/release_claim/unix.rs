use flyenv_shared::Result;
use rustix::fs::{AtFlags, Dir, FileType, fstat, statat, unlinkat};
use std::{
    fs,
    path::{Path, PathBuf},
};
use std::{
    fs::File,
    io::Error as IoError,
    os::unix::fs::{FileExt, MetadataExt},
};

use super::MARKER;

pub struct ReleaseClaim {
    directory: File,
    held: File,
    path: PathBuf,
    release: String,
}
impl ReleaseClaim {
    pub fn create(directory: &Path, release: &str) -> Result<Self> {
        use std::io::Write;
        let parent = File::open(directory)?;
        let mut file = tempfile::NamedTempFile::new_in(directory)?;
        writeln!(file, "{release}")?;
        let held = file
            .persist_noclobber(directory.join(MARKER))
            .map_err(|e| e.error)?;
        Ok(Self {
            directory: parent,
            held,
            path: directory.to_owned(),
            release: release.to_owned(),
        })
    }
    pub fn relinquish(self) -> Result<()> {
        // Reaping the candidate precedes this call. Never claim a replacement
        // directory, an imported marker, a partial database, or a linked receipt.
        let held_dir = self.directory.metadata()?;
        let Ok(path_dir) = fs::symlink_metadata(&self.path) else {
            return Ok(());
        };
        if self.path.canonicalize().ok().as_ref() != Some(&self.path)
            || (held_dir.dev(), held_dir.ino()) != (path_dir.dev(), path_dir.ino())
        {
            return Ok(());
        }
        let mut contents = Dir::read_from(&self.directory).map_err(IoError::from)?;
        for entry in &mut contents {
            let entry = entry.map_err(IoError::from)?;
            if !matches!(
                entry.file_name().to_bytes(),
                b"." | b".." | b".flyenv-release"
            ) {
                return Ok(());
            }
        }
        let held = fstat(&self.held).map_err(IoError::from)?;
        let matches = || -> Result<bool> {
            match statat(&self.directory, MARKER, AtFlags::SYMLINK_NOFOLLOW) {
                Ok(stat) => Ok(
                    FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile
                        && stat.st_nlink == 1
                        && (stat.st_dev, stat.st_ino) == (held.st_dev, held.st_ino),
                ),
                Err(rustix::io::Errno::NOENT) => Ok(false),
                Err(e) => Err(IoError::from(e).into()),
            }
        };
        let mut bytes = [0; 128];
        let n = self.held.read_at(&mut bytes, 0)?;
        if bytes[..n] == *format!("{}\n", self.release).as_bytes() && matches()? {
            unlinkat(&self.directory, MARKER, AtFlags::empty()).map_err(IoError::from)?;
        }
        Ok(())
    }
}
