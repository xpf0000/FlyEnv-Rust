//! The caller authorizes the module directory and holds its configuration lock.
use flyenv_shared::{Error, Result};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::{
    fs::{self, Metadata, OpenOptions},
    io::{ErrorKind, Read, Write},
    path::Path,
};

fn unsafe_path() -> Error {
    Error::new(
        "invalidConfigPath",
        "Expected a private regular configuration file.",
    )
}

pub(crate) fn directory(root: &Path) -> Result<()> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    builder.mode(0o700);
    builder.recursive(true).create(root)?;
    verify_directory(root)
}

fn verify_directory(root: &Path) -> Result<()> {
    if !root.symlink_metadata()?.is_dir() {
        return Err(unsafe_path());
    }
    Ok(())
}

fn regular(meta: Metadata) -> Result<()> {
    #[cfg(unix)]
    if meta.nlink() != 1 {
        return Err(unsafe_path());
    }
    if !meta.is_file() {
        return Err(unsafe_path());
    }
    Ok(())
}

pub(crate) fn exists(path: &Path) -> Result<bool> {
    verify_directory(path.parent().ok_or_else(unsafe_path)?)?;
    match path.symlink_metadata() {
        Ok(meta) => regular(meta).map(|()| true),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(false),
        Err(err) => Err(err.into()),
    }
}

const MAX_CONFIG: usize = 8 * 1024 * 1024;
fn check_size(size: usize) -> Result<()> {
    if size > MAX_CONFIG {
        return Err(Error::new("size", "Configuration exceeds 8 MiB"));
    }
    Ok(())
}

pub fn read(path: &Path) -> Result<String> {
    if !exists(path)? {
        return Err(Error::new("missing", "Configuration file not found."));
    }
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    let file = options.read(true).open(path)?;
    regular(file.metadata()?)?;
    let mut content = String::new();
    file.take(MAX_CONFIG as u64 + 1)
        .read_to_string(&mut content)?;
    check_size(content.len())?;
    Ok(content)
}

pub fn write(path: &Path, content: &str, create: bool) -> Result<()> {
    check_size(content.len())?;
    let parent = path.parent().ok_or_else(unsafe_path)?;
    verify_directory(parent)?;
    let mut stage = tempfile::Builder::new()
        .prefix(".write-")
        .tempfile_in(parent)?;
    stage.write_all(content.as_bytes())?;
    stage.as_file().sync_all()?;
    let published = if create || !exists(path)? {
        stage.persist_noclobber(path)
    } else {
        stage.persist(path)
    };
    published.map_err(|e| e.error)?;
    Ok(())
}

pub(super) fn remove(path: &Path) -> Result<()> {
    if !exists(path)? {
        return Err(Error::new("missing", "Configuration file not found."));
    }
    Ok(fs::remove_file(path)?)
}

#[test]
fn oversize_profiles_cannot_be_loaded_or_published() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("large.toml");
    fs::File::create(&path)?.set_len(MAX_CONFIG as u64 + 1)?;
    assert_eq!(read(&path).unwrap_err().code, "size");
    assert_eq!(
        write(&path, &"x".repeat(MAX_CONFIG + 1), false)
            .unwrap_err()
            .code,
        "size"
    );
    Ok(())
}
