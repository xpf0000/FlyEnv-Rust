//! Same inode and flock protocol as DataRootLease and fs-native-extensions/apple.c.
use rustix::fs::{FlockOperation, Mode, OFlags, flock, openat};
use std::{
    fs::{File, Metadata},
    io,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};
pub struct Lease {
    root: PathBuf,
    directory: File,
    file: File,
}
fn same(a: &Metadata, b: &Metadata) -> bool {
    a.dev() == b.dev() && a.ino() == b.ino()
}
const LOCK: &str = ".flyenv-owner.lock";
impl Lease {
    pub fn acquire(root: &Path) -> Result<Self, &'static str> {
        let lease = Self::open(root).map_err(|_| "data_root_unavailable")?;
        if !lease.valid() {
            return Err("data_root_unavailable");
        }
        flock(&lease.file, FlockOperation::NonBlockingLockExclusive).map_err(|_| "owner_busy")?;
        if !lease.valid() {
            return Err("data_root_unavailable");
        }
        Ok(lease)
    }
    fn open(root: &Path) -> io::Result<Self> {
        if !root.is_absolute() || root.canonicalize()? != root {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let flags = OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
        let dir_flags = flags | OFlags::DIRECTORY | OFlags::RDONLY;
        let mut directory = File::from(rustix::fs::open("/", dir_flags, Mode::empty())?);
        for component in root.components().skip(1) {
            let std::path::Component::Normal(part) = component else {
                return Err(io::ErrorKind::InvalidInput.into());
            };
            directory = File::from(openat(&directory, part, dir_flags, Mode::empty())?);
        }
        if !same(&directory.metadata()?, &root.symlink_metadata()?) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let file = File::from(openat(
            &directory,
            LOCK,
            flags | OFlags::CREATE | OFlags::RDWR,
            Mode::from_raw_mode(0o600),
        )?);
        Ok(Self {
            root: root.to_owned(),
            directory,
            file,
        })
    }
    pub fn valid(&self) -> bool {
        self.check().unwrap_or(false)
    }
    fn check(&self) -> io::Result<bool> {
        let root = self.root.symlink_metadata()?;
        let file = self.file.metadata()?;
        let named = self.root.join(LOCK).symlink_metadata()?;
        Ok(self.root.canonicalize()? == self.root
            && root.is_dir()
            && same(&root, &self.directory.metadata()?)
            && file.is_file()
            && file.nlink() == 1
            && same(&file, &named))
    }
}
