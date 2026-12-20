//! Short, stable socket address for the same private application root across launches.
use flyenv_shared::{Error, Result};
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    os::unix::fs::{DirBuilderExt, MetadataExt},
    path::{Path, PathBuf},
};

pub(super) struct Sockets {
    directory: PathBuf,
    uid: u32,
    inode: u64,
}
impl Sockets {
    pub fn open(root: &Path) -> Result<Self> {
        let uid = root.metadata()?.uid();
        let digest = format!("{:x}", Sha256::digest(root.as_os_str().as_encoded_bytes()));
        let directory = Path::new("/tmp")
            .canonicalize()?
            .join(format!("flyenv-db-{uid}-{}", &digest[..24]));
        match fs::DirBuilder::new().mode(0o700).create(&directory) {
            Ok(()) => (),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
            Err(e) => return Err(e.into()),
        }
        let meta = directory.symlink_metadata()?;
        let session = Self {
            directory,
            uid,
            inode: meta.ino(),
        };
        session.checked()?;
        Ok(session)
    }
    pub fn checked(&self) -> Result<&Path> {
        let m = self.directory.symlink_metadata()?;
        if !m.is_dir() || m.ino() != self.inode || m.uid() != self.uid || m.mode() & 0o777 != 0o700
        {
            return Err(Error::new(
                "ownership",
                "The private SQL socket directory changed",
            ));
        }
        Ok(&self.directory)
    }
}
impl Drop for Sockets {
    fn drop(&mut self) {
        if self.checked().is_ok() {
            let _ = fs::remove_dir(&self.directory);
        }
    }
}

// Shared between option parsing and the generated single-quoted PHP literal.
pub(super) fn valid_path(value: &str) -> bool {
    value.starts_with('/')
        && !value.ends_with('/')
        && value.trim() == value
        && value.len() <= 103
        && !value.contains(['\\', '"', '\'', '#', ';'])
        && !value.chars().any(char::is_control)
        && !value.split('/').any(|part| matches!(part, "." | ".."))
}

pub(super) fn available(path: &Path) -> Result<()> {
    if !path.parent().is_some_and(Path::is_dir) {
        return Err(Error::new("path", "SQL socket directory does not exist"));
    }
    let mut lock = path.as_os_str().to_owned();
    lock.push(".lock");
    for entry in [path, Path::new(&lock)] {
        match entry.symlink_metadata() {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
            Ok(_) => {
                return Err(Error::new(
                    "inUse",
                    format!("SQL socket or lock already exists: {}", entry.display()),
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_replace_a_socket_symlink_or_lock() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("mysql.sock");
        let lock = temp.path().join("mysql.sock.lock");
        fs::write(&lock, b"foreign").unwrap();
        assert!(available(&path).is_err());
        assert_eq!(fs::read(&lock).unwrap(), b"foreign");
        fs::remove_file(&lock).unwrap();
        std::os::unix::fs::symlink(&lock, &path).unwrap();
        assert!(available(&path).is_err());
        assert!(path.is_symlink());
        fs::remove_file(&path).unwrap();
        let _server = std::os::unix::net::UnixListener::bind(&path).unwrap();
        assert!(available(&path).is_err());
        std::os::unix::net::UnixStream::connect(&path).unwrap();
    }
}
