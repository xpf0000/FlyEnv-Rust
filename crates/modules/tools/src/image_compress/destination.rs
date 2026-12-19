use super::*;
use rustix::fs::{
    AtFlags, Mode, OFlags, RenameFlags, mkdirat, open, openat, renameat_with, unlinkat,
};
use std::{ffi::OsStr, io, os::unix::fs::MetadataExt, path::Component};

const DIR: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

pub struct Directory(File);
pub struct Source {
    dir: Directory,
    file: File,
}

fn name(path: &Path) -> Result<&OsStr> {
    path.file_name()
        .ok_or_else(|| problem("Missing image filename"))
}

fn same(left: &fs::Metadata, right: &fs::Metadata) -> bool {
    (left.dev(), left.ino()) == (right.dev(), right.ino())
}

impl Source {
    pub fn new(path: &Path) -> Result<Self> {
        let dir = Directory::open(
            path.parent()
                .ok_or_else(|| problem("Missing source directory"))?,
        )?;
        let file = dir.read(path)?;
        Ok(Self { dir, file })
    }

    pub fn bytes(&self) -> Result<Vec<u8>> {
        read_bytes(&self.file)
    }

    fn verify(&self, path: &Path, bytes: &[u8]) -> Result<()> {
        let file = self.dir.read(path)?;
        let old = self.file.metadata()?;
        if !same(&old, &file.metadata()?)
            || old.nlink() != 1
            || old.permissions().readonly()
            || read_bytes(&file)? != bytes
        {
            return Err(problem("Source image changed, linked or read-only"));
        }
        Ok(())
    }

    pub fn publish(
        &self,
        source: &Path,
        bytes: &[u8],
        output: &Path,
        encoded: &[u8],
    ) -> Result<()> {
        let replacing = source == output;
        self.dir.write(output, encoded, replacing, |file| {
            self.verify(source, bytes)?;
            if replacing {
                file.set_permissions(self.file.metadata()?.permissions())?;
            }
            Ok(())
        })
    }
}

fn read_bytes(file: &File) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    file.take(INPUT_LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > INPUT_LIMIT {
        return Err(problem("Image exceeds 128 MiB"));
    }
    Ok(bytes)
}

impl Directory {
    pub fn open(path: &Path) -> Result<Self> {
        let root = Self(
            open("/", DIR, Mode::empty())
                .map_err(io::Error::from)?
                .into(),
        );
        root.walk(path.strip_prefix("/").map_err(problem)?, false)
    }

    fn walk(&self, relative: &Path, create: bool) -> Result<Self> {
        let mut dir = self.0.try_clone()?;
        for part in relative.components() {
            let Component::Normal(segment) = part else {
                return Err(problem("Invalid output directory"));
            };
            if create {
                match mkdirat(&dir, segment, Mode::RWXU) {
                    Ok(()) | Err(rustix::io::Errno::EXIST) => (),
                    Err(error) => return Err(io::Error::from(error).into()),
                }
            }
            dir = openat(&dir, segment, DIR, Mode::empty())
                .map_err(io::Error::from)?
                .into();
        }
        Ok(Self(dir))
    }

    fn read(&self, path: &Path) -> Result<File> {
        let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK | OFlags::NOFOLLOW;
        let file = File::from(
            openat(&self.0, name(path)?, flags, Mode::empty()).map_err(io::Error::from)?,
        );
        if !file.metadata()?.is_file() {
            return Err(problem("Select a regular image file"));
        }
        Ok(file)
    }

    pub fn save(&self, base: &Path, path: &Path, bytes: &[u8], backup: bool) -> Result<()> {
        let parent = path
            .parent()
            .ok_or_else(|| problem("Missing output directory"))?;
        if !same(&self.0.metadata()?, &fs::metadata(base)?) {
            return Err(problem("Output directory changed"));
        }
        let dir = self.walk(parent.strip_prefix(base).map_err(problem)?, true)?;
        if backup && path.try_exists()? {
            let file = dir.read(path)?;
            if file.metadata()?.nlink() != 1 || read_bytes(&file)? != bytes {
                return Err(problem("A different backup already exists"));
            }
            return Ok(());
        }
        dir.write(path, bytes, false, |_| Ok(()))
    }

    fn write(
        &self,
        path: &Path,
        bytes: &[u8],
        replace: bool,
        verify: impl FnOnce(&File) -> Result<()>,
    ) -> Result<()> {
        let parent = path
            .parent()
            .ok_or_else(|| problem("Missing output directory"))?;
        let target = name(path)?;
        let scratch = format!(".flyenv-image-{:016x}", getrandom::u64().map_err(problem)?);
        let flags =
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC | OFlags::NOFOLLOW;
        let mut file = File::from(
            openat(&self.0, scratch.as_str(), flags, Mode::RUSR | Mode::WUSR)
                .map_err(io::Error::from)?,
        );
        let result = (|| {
            file.write_all(bytes)?;
            file.sync_all()?;
            verify(&file)?;
            if !same(&self.0.metadata()?, &Self::open(parent)?.0.metadata()?)
                || !same(
                    &file.metadata()?,
                    &self.read(Path::new(&scratch))?.metadata()?,
                )
            {
                return Err(problem("Output file or directory changed"));
            }
            let flags = if replace {
                RenameFlags::empty()
            } else {
                RenameFlags::NOREPLACE
            };
            renameat_with(&self.0, scratch.as_str(), &self.0, target, flags)
                .map_err(io::Error::from)?;
            Ok(())
        })();
        if result.is_err() {
            let _ = unlinkat(&self.0, scratch.as_str(), AtFlags::empty());
        }
        result
    }
}
