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
