//! Production adapters have a fixed application data root. Resolve each
//! component by descriptor before creating anything or starting a worker.
use super::{Installation, unavailable};
use flyenv_shared::Result;
use rustix::fs::{Mode, OFlags, mkdirat, open, openat};
use std::{
    fs::File,
    os::unix::fs::MetadataExt,
    path::{Component, Path, PathBuf},
    sync::OnceLock,
};

pub(super) struct Root {
    path: PathBuf,
    original: OnceLock<File>,
}

const DIRECTORY: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

fn directory(path: &Path) -> Result<File> {
    if !path.is_absolute() {
        return Err(unavailable());
    }
    let mut fd = open("/", DIRECTORY, Mode::empty()).map_err(|_| unavailable())?;
    for part in path.components() {
        match part {
            Component::RootDir => continue,
            Component::Normal(name) => {
                fd = openat(&fd, name, DIRECTORY, Mode::empty()).map_err(|_| unavailable())?
            }
            _ => return Err(unavailable()),
        }
    }
    Ok(File::from(fd))
}

fn identity(file: &File) -> Result<(u64, u64)> {
    let stat = file.metadata().map_err(|_| unavailable())?;
    Ok((stat.dev(), stat.ino()))
}

impl Root {
    pub(super) fn new(path: PathBuf) -> Self {
        // Some first-run callers create the application root after constructing
        // the catalog. Pin the first successful open and never follow an alias.
        let original = OnceLock::new();
        if let Ok(file) = directory(&path) {
            drop(original.set(file));
        }
        Self { path, original }
    }

    pub(super) fn validate(&self, install: &Installation) -> Result<()> {
        let id = Path::new(&install.plugin_id);
        if id.file_name() != Some(id.as_os_str())
            || install.data_root != self.path.join("plugin-data").join(id)
        {
            return Err(unavailable());
        }
        Ok(())
    }

    pub(super) fn prepare(&self, install: &Installation) -> Result<PathBuf> {
        self.validate(install)?;
        let current = directory(&self.path)?;
        let current_id = identity(&current)?;
        let root = self.original.get_or_init(|| current);
        if identity(root)? != current_id {
            return Err(unavailable());
        }
        let mut parent = root.try_clone().map_err(|_| unavailable())?;
        for name in ["plugin-data", install.plugin_id.as_str()] {
            match mkdirat(&parent, name, Mode::RWXU) {
                Ok(()) | Err(rustix::io::Errno::EXIST) => (),
                Err(_) => return Err(unavailable()),
            }
            parent = File::from(
                openat(&parent, name, DIRECTORY, Mode::empty()).map_err(|_| unavailable())?,
            );
        }
        let target = &install.data_root;
        if target.canonicalize().map_err(|_| unavailable())? != *target
            || identity(&directory(target)?)? != identity(&parent)?
        {
            return Err(unavailable());
        }
        Ok(target.clone())
    }
}
