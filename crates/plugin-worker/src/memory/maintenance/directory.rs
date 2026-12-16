//! Keep moves anchored to open directories. A backup path and its manifest
//! are caller-controlled. Never follow a link in either payload tree.
use super::{Checked, FAILED, INVALID, MAX_ENTRIES};
use rustix::fs::{
    AtFlags, Dir, FileType, Mode, OFlags, RenameFlags, fstat, mkdirat, open, openat, renameat,
    renameat_with, statat, unlinkat,
};
use rustix::io::Errno;
use std::{
    fs::{self, File},
    io::{Read, Write},
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};
use uuid::Uuid;

const FLAGS: OFlags = OFlags::DIRECTORY
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC)
    .union(OFlags::RDONLY);

pub(super) struct Directory {
    pub path: PathBuf,
    fd: File,
}

impl Directory {
    pub fn open(path: &Path) -> Checked<Self> {
        let fd = File::from(open(path, FLAGS, Mode::empty()).map_err(|_| INVALID)?);
        let dir = Self {
            path: path.into(),
            fd,
        };
        dir.verify()?;
        Ok(dir)
    }
    pub fn verify(&self) -> Checked<()> {
        let opened = self.fd.metadata().map_err(|_| FAILED)?;
        let name = self.path.symlink_metadata().map_err(|_| FAILED)?;
        if !name.is_dir() || (opened.dev(), opened.ino()) != (name.dev(), name.ino()) {
            return Err(INVALID);
        }
        Ok(())
    }
    pub fn child(&self, name: &str) -> Checked<Self> {
        let fd = File::from(openat(&self.fd, name, FLAGS, Mode::empty()).map_err(|_| INVALID)?);
        Ok(Self {
            path: self.path.join(name),
            fd,
        })
    }
    pub fn make(&self, name: &str) -> Checked<Self> {
        mkdirat(&self.fd, name, Mode::from_raw_mode(0o700)).map_err(|_| FAILED)?;
        self.child(name)
    }
    pub fn parent_of<'a>(&self, path: &'a str) -> Checked<(Self, &'a str)> {
        let mut parent = Self {
            path: self.path.clone(),
            fd: self.fd.try_clone().map_err(|_| FAILED)?,
        };
        let mut parts = path.split('/');
        let name = parts.next_back().ok_or(INVALID)?;
        for part in parts {
            parent = parent.child(part)?;
        }
        Ok((parent, name))
    }
    pub fn kind(&self, name: &str) -> Checked<Option<FileType>> {
        match statat(&self.fd, name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(stat) => Ok(Some(FileType::from_raw_mode(stat.st_mode))),
            Err(Errno::NOENT) => Ok(None),
            Err(_) => Err(FAILED),
        }
    }
    pub fn names(&self) -> Checked<Vec<String>> {
        let mut names = vec![];
        for entry in Dir::read_from(&self.fd).map_err(|_| FAILED)? {
            let entry = entry.map_err(|_| FAILED)?;
            let name = entry.file_name().to_str().map_err(|_| INVALID)?;
            if matches!(name, "." | "..") {
                continue;
            }
            if names.len() > MAX_ENTRIES {
                return Err(INVALID);
            }
            names.push(name.to_owned());
        }
        names.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
        Ok(names)
    }
    pub fn read(&self, name: &str, limit: usize) -> Checked<Vec<u8>> {
        if self.kind(name)? != Some(FileType::RegularFile) {
            return Err(INVALID);
        }
        let flags = OFlags::NOFOLLOW | OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK;
        let mut file =
            File::from(openat(&self.fd, name, flags, Mode::empty()).map_err(|_| INVALID)?);
        let opened = fstat(&file).map_err(|_| FAILED)?;
        if FileType::from_raw_mode(opened.st_mode) != FileType::RegularFile
            || opened.st_size as usize > limit
        {
            return Err(INVALID);
        }
        let mut bytes = vec![0; opened.st_size as usize];
        file.read_exact(&mut bytes).map_err(|_| INVALID)?;
        let named = statat(&self.fd, name, AtFlags::SYMLINK_NOFOLLOW).map_err(|_| INVALID)?;
        if (
            opened.st_dev,
            opened.st_ino,
            opened.st_size,
            opened.st_ctime,
            opened.st_ctime_nsec,
        ) != (
            named.st_dev,
            named.st_ino,
            named.st_size,
            named.st_ctime,
            named.st_ctime_nsec,
        ) {
            return Err(INVALID);
        }
        Ok(bytes)
    }
    pub fn write(&self, name: &str, bytes: &[u8]) -> Checked<()> {
        let flags =
            OFlags::NOFOLLOW | OFlags::WRONLY | OFlags::CLOEXEC | OFlags::CREATE | OFlags::EXCL;
        let mut file = File::from(
            openat(&self.fd, name, flags, Mode::from_raw_mode(0o600)).map_err(|_| FAILED)?,
        );
        file.write_all(bytes)
            .and_then(|_| file.sync_all())
            .map_err(|_| FAILED)
    }
    pub fn sync(&self) -> Checked<()> {
        self.fd.sync_all().map_err(|_| FAILED)
    }
    pub fn remove(&self, name: &str) -> Checked<()> {
        unlinkat(&self.fd, name, AtFlags::empty()).map_err(|_| FAILED)
    }
    pub fn move_to(&self, name: &str, other: &Self, new_name: &str) -> Checked<()> {
        self.verify()?;
        other.verify()?;
        renameat_with(&self.fd, name, &other.fd, new_name, RenameFlags::NOREPLACE)
            .map_err(|_| FAILED)
    }
    pub fn save(&self, name: &str, bytes: &[u8], initial: bool) -> Checked<()> {
        let tmp = format!(".memory-{}.tmp", Uuid::new_v4());
        let result = (|| {
            self.write(&tmp, bytes)?;
            if initial {
                self.move_to(&tmp, self, name)?;
            } else {
                if self.kind(name)? != Some(FileType::RegularFile) {
                    return Err(INVALID);
                }
                renameat(&self.fd, tmp.as_str(), &self.fd, name).map_err(|_| FAILED)?;
            }
            self.sync()
        })();
        if result.is_err() {
            let _ = self.remove(&tmp);
        }
        result
    }
    // Only for scratch trees this operation created or validated on recovery.
    pub fn discard(&self) -> Checked<()> {
        self.verify()?;
        fs::remove_dir_all(&self.path).map_err(|_| FAILED)
    }
}
