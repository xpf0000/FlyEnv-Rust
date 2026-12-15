//! Files are opened relative to the explicitly selected directory handle.

use cap_std::fs::Dir;
use rustix::fs::{Mode, OFlags, open, openat};
use std::{
    fs::{File, Metadata},
    io,
    path::{Component, Path},
};

pub struct Root {
    dir: Dir,
    name: String,
}

pub enum Entry {
    File(File, Metadata),
    Directory(Dir),
}

impl Root {
    pub fn open(path: &Path) -> io::Result<Self> {
        if !path.is_absolute() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let fd = open(
            "/",
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
            Mode::empty(),
        )?;
        let mut dir = Dir::from_std_file(File::from(fd));
        for component in path.components().skip(1) {
            let Component::Normal(name) = component else {
                return Err(io::ErrorKind::InvalidInput.into());
            };
            dir = open_child_directory(&dir, name)?;
        }
        Ok(Self {
            dir,
            name: path
                .file_name()
                .map_or_else(|| "/".into(), |name| name.to_string_lossy().into_owned()),
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn entry(&self, parts: &[&str]) -> io::Result<Entry> {
        if parts
            .iter()
            .any(|part| part.is_empty() || matches!(*part, "." | "..") || part.contains('/'))
        {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let Some((&last, parents)) = parts.split_last() else {
            return self.dir.try_clone().map(Entry::Directory);
        };
        let mut parent = self.dir.try_clone()?;
        for &name in parents {
            parent = open_child_directory(&parent, name)?;
        }
        let fd = openat(
            &parent,
            last,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        )?;
        let file = File::from(fd);
        let metadata = file.metadata()?;
        if metadata.is_dir() {
            Ok(Entry::Directory(Dir::from_std_file(file)))
        } else if metadata.is_file() {
            Ok(Entry::File(file, metadata))
        } else {
            Err(io::ErrorKind::NotFound.into())
        }
    }
}

fn open_child_directory(dir: &Dir, name: impl rustix::path::Arg) -> io::Result<Dir> {
    let fd = openat(
        dir,
        name,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )?;
    Ok(Dir::from_std_file(File::from(fd)))
}
