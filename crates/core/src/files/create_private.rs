use flyenv_shared::{Error, Result};
use rustix::fs::{
    AtFlags, Mode, OFlags, RenameFlags, open, openat, renameat_with, statat, unlinkat,
};
use std::{
    fs::File,
    io,
    os::unix::fs::MetadataExt,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

/// Initialize a single missing file. Keep staging, publication and cleanup relative
/// to the original directory even if the path changes while writing the data.
pub fn create_private_file(
    root: &Path,
    name: &str,
    guard: impl Fn() -> Result<()>,
    write: impl FnOnce(&mut File) -> Result<()>,
) -> Result<()> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let changed = || Error::new("ownership", root.display());
    if Path::new(name).file_name().and_then(|n| n.to_str()) != Some(name) {
        return Err(changed());
    }
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW;
    let parent = File::from(open(root, flags, Mode::empty()).map_err(io::Error::from)?);
    let original = parent.metadata()?;
    let check = || -> Result<()> {
        guard()?;
        let named = root.symlink_metadata()?;
        if (original.dev(), original.ino()) != (named.dev(), named.ino())
            || root.canonicalize()? != root
        {
            return Err(changed());
        }
        Ok(())
    };
    check()?;
    let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let (temp, mut file) = loop {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let temp = format!(".flyenv-init-{}-{id}", std::process::id());
        match openat(&parent, &temp, flags, Mode::RUSR | Mode::WUSR) {
            Ok(fd) => break (temp, File::from(fd)),
            Err(rustix::io::Errno::EXIST) => check()?,
            Err(error) => return Err(io::Error::from(error).into()),
        }
    };
    let ours = |file: &File| -> Result<bool> {
        let meta = file.metadata()?;
        let entry = statat(&parent, &temp, AtFlags::SYMLINK_NOFOLLOW).map_err(io::Error::from)?;
        Ok(meta.nlink() == 1 && meta.dev() == entry.st_dev as u64 && meta.ino() == entry.st_ino)
    };
    let result = (|| {
        write(&mut file)?;
        check()?;
        if !ours(&file)? {
            return Err(changed());
        }
        renameat_with(&parent, &temp, &parent, name, RenameFlags::NOREPLACE)
            .map_err(io::Error::from)?;
        Ok(())
    })();
    if result.is_err() && ours(&file).unwrap_or(false) {
        let _ = unlinkat(&parent, &temp, AtFlags::empty());
    }
    result
}

/// Rename a revision-checked document within its existing directory, without
/// replacing a destination that appeared after the operation was prepared.
#[cfg(target_os = "macos")]
pub fn move_private_file(path: &Path, name: &str, revision: &str, identity: &str) -> Result<()> {
    let changed = || Error::new("conflict", "The selected document changed");
    let root = path.parent().ok_or_else(changed)?;
    let original = path.file_name().ok_or_else(changed)?;
    if Path::new(name).file_name().and_then(|n| n.to_str()) != Some(name) {
        return Err(changed());
    }
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW;
    let parent = File::from(open(root, flags, Mode::empty()).map_err(io::Error::from)?);
    super::checked_private_file(path, root)?;
    if super::read_config(path, root)?.revision != revision {
        return Err(changed());
    }
    let entry = statat(&parent, original, AtFlags::SYMLINK_NOFOLLOW).map_err(io::Error::from)?;
    let meta = path.symlink_metadata()?;
    if !meta.is_file()
        || meta.nlink() != 1
        || super::file_id(&meta)? != identity
        || (entry.st_dev as u64, entry.st_ino) != (meta.dev(), meta.ino())
        || super::file_id(&parent.metadata()?)? != super::file_id(&root.symlink_metadata()?)?
        || root.canonicalize()? != root
    {
        return Err(changed());
    }
    renameat_with(&parent, original, &parent, name, RenameFlags::NOREPLACE)
        .map_err(io::Error::from)?;
    Ok(())
}
