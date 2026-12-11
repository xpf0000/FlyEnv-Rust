//! Private lease and a fixed, descriptor-relative license record.
use super::{DIRECTORY, RECORD};
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use rustix::fs::{
    AtFlags, FileType, Mode, OFlags, Stat, fstat, open, openat, renameat, statat, unlinkat,
};
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
};

const DIR: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);
const READ: OFlags = OFlags::RDONLY
    .union(OFlags::NOFOLLOW)
    .union(OFlags::NONBLOCK)
    .union(OFlags::CLOEXEC);
const LIMIT: u64 = 8192;

pub(super) struct Storage {
    owner: ManagedDirectory,
    directory: File,
}

impl Drop for Storage {
    fn drop(&mut self) {
        // A child can briefly retain a duplicate file description after its owner exits.
        if let Some(lease) = std::sync::Arc::get_mut(&mut self.owner.lease) {
            let _ = lease.unlock();
        }
    }
}

impl Storage {
    pub(super) fn open(root: &Path) -> Result<Self> {
        let owner = ManagedDirectory::open(root, DIRECTORY)?;
        let directory = File::from(open(&owner.path, DIR, Mode::empty()).map_err(io)?);
        let storage = Self { owner, directory };
        storage.verify()?;
        storage.initialize()?;
        storage.verify()?;
        Ok(storage)
    }

    pub(super) fn read(&self) -> Result<Option<Vec<u8>>> {
        self.verify()?;
        let Some(expected) = self.record()? else {
            return Ok(None);
        };
        let mut file =
            File::from(openat(&self.directory, RECORD, READ, Mode::empty()).map_err(io)?);
        if !unchanged(&expected, &fstat(&file).map_err(io)?) {
            return Err(changed());
        }
        let mut bytes = Vec::new();
        Read::by_ref(&mut file)
            .take(LIMIT + 1)
            .read_to_end(&mut bytes)?;
        self.verify()?;
        if !self
            .record()?
            .is_some_and(|actual| unchanged(&expected, &actual))
        {
            return Err(changed());
        }
        Ok(Some(bytes))
    }

    pub(super) fn save(&self, bytes: &[u8]) -> Result<()> {
        self.verify()?;
        let previous = self.record()?;
        let nonce = getrandom::u64()
            .map_err(|_| Error::new("random", "Could not stage the offline license"))?;
        let temporary = format!(".offline-{nonce:016x}.tmp");
        let mut file = File::from(
            openat(
                &self.directory,
                temporary.as_str(),
                OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::RUSR | Mode::WUSR,
            )
            .map_err(io)?,
        );
        let result = (|| {
            file.write_all(bytes)?;
            file.sync_all()?;
            self.verify()?;
            let staged = statat(
                &self.directory,
                temporary.as_str(),
                AtFlags::SYMLINK_NOFOLLOW,
            )
            .map_err(io)?;
            if !unchanged(&staged, &fstat(&file).map_err(io)?) {
                return Err(changed());
            }
            match (previous, self.record()?) {
                (None, None) => (),
                (Some(before), Some(now)) if unchanged(&before, &now) => (),
                _ => return Err(changed()),
            }
            renameat(&self.directory, temporary.as_str(), &self.directory, RECORD).map_err(io)?;
            self.verify()
        })();
        if result.is_err() {
            // A failed pre-publication write can only remove its own staged name.
            if let (Ok(current), Ok(owned)) = (
                statat(
                    &self.directory,
                    temporary.as_str(),
                    AtFlags::SYMLINK_NOFOLLOW,
                ),
                fstat(&file),
            ) && same_object(&current, &owned)
            {
                let _ = unlinkat(&self.directory, temporary.as_str(), AtFlags::empty());
            }
        }
        result
    }

    fn initialize(&self) -> Result<()> {
        let directory = &self.directory;
        match statat(directory, "initialized", AtFlags::SYMLINK_NOFOLLOW) {
            Ok(st) if private_file(&st) => Ok(()),
            Err(rustix::io::Errno::NOENT) => {
                let pending =
                    statat(directory, "initializing", AtFlags::SYMLINK_NOFOLLOW).map_err(io)?;
                if !private_file(&pending) {
                    return Err(changed());
                }
                renameat(directory, "initializing", directory, "initialized").map_err(io)
            }
            _ => Err(changed()),
        }
    }

    fn record(&self) -> Result<Option<Stat>> {
        match statat(&self.directory, RECORD, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(st) if private_file(&st) => Ok(Some(st)),
            Ok(_) => Err(changed()),
            Err(rustix::io::Errno::NOENT) => Ok(None),
            Err(error) => Err(io(error)),
        }
    }

    fn verify(&self) -> Result<()> {
        let current = open(&self.owner.path, DIR, Mode::empty()).map_err(|_| changed())?;
        let expected = fstat(&self.directory).map_err(io)?;
        let actual = fstat(&current).map_err(io)?;
        let lease = statat(&self.directory, "instance.lock", AtFlags::SYMLINK_NOFOLLOW)
            .map_err(|_| changed())?;
        let owned_lease = fstat(self.owner.lease.as_ref()).map_err(io)?;
        if same_object(&expected, &actual)
            && same_object(&lease, &owned_lease)
            && private_file(&lease)
        {
            Ok(())
        } else {
            Err(changed())
        }
    }
}

fn same_object(left: &Stat, right: &Stat) -> bool {
    (left.st_dev, left.st_ino) == (right.st_dev, right.st_ino)
}

fn unchanged(expected: &Stat, actual: &Stat) -> bool {
    same_object(expected, actual)
        && private_file(actual)
        && (expected.st_size, expected.st_ctime, expected.st_ctime_nsec)
            == (actual.st_size, actual.st_ctime, actual.st_ctime_nsec)
}

fn private_file(stat: &Stat) -> bool {
    FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile && stat.st_nlink == 1
}

fn changed() -> Error {
    Error::new("licenseStore", "Offline license storage identity changed")
}

fn io(error: rustix::io::Errno) -> Error {
    std::io::Error::from(error).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn final_owner_releases_the_lease_while_a_duplicate_descriptor_is_open() {
        let root = tempfile::tempdir().unwrap();
        let storage = Storage::open(root.path()).unwrap();
        let inherited = storage.owner.lease.try_clone().unwrap();
        drop(storage);
        let next = Storage::open(root.path()).unwrap();
        drop(inherited);
        assert!(next.read().unwrap().is_none());
    }

    #[test]
    fn remaining_shared_owner_keeps_the_license_root_exclusive() {
        let root = tempfile::tempdir().unwrap();
        let storage = Storage::open(root.path()).unwrap();
        let other = Arc::clone(&storage.owner.lease);
        drop(storage);
        assert_eq!(Storage::open(root.path()).err().unwrap().code, "inUse");
        // The shared owner still controls the lease until it releases it.
        other.unlock().unwrap();
        Storage::open(root.path()).unwrap();
    }
}
