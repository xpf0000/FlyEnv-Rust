//! Install the bridge next to this application's data, never in the signed bundle.
use flyenv_shared::{Error, Result, lock};
use rustix::fs::{
    AtFlags, Mode, OFlags, RenameFlags, mkdirat, open, openat, renameat_with, unlinkat,
};
use sha2::{Digest, Sha256};
use std::{
    fs::{DirBuilder, File},
    io::{self, Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt},
    path::{Component, Path, PathBuf},
    sync::Mutex,
};

const NAME: &str = "flyenv-mcp-stdio.mjs";
const SCRIPT: &str = include_str!("flyenv-mcp-stdio.mjs");
const MARKER: &str = "\n// FlyEnv managed stdio bridge SHA256 ";
static INSTALL: Mutex<()> = Mutex::new(());

// Keep a checksum *of the installed version* in its own trailing JS comment.
// This distinguishes an earlier version from an unrelated or locally edited file.
fn packaged(source: &str) -> String {
    format!("{source}{MARKER}{:x}\n", Sha256::digest(source.as_bytes()))
}

fn refused() -> Error {
    Error::new(
        "ownership",
        "The MCP bridge path is not an unchanged FlyEnv script",
    )
}

fn directory(root: &Path) -> Result<File> {
    if !root.is_absolute()
        || root.is_symlink()
        || root.components().any(|p| matches!(p, Component::ParentDir))
    {
        return Err(refused());
    }
    DirBuilder::new().recursive(true).mode(0o700).create(root)?;
    let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::DIRECTORY | OFlags::NOFOLLOW_ANY;
    let base = open(root.canonicalize()?, flags, Mode::empty()).map_err(io::Error::from)?;
    match mkdirat(&base, "mcp", Mode::RWXU) {
        Ok(()) | Err(rustix::io::Errno::EXIST) => (),
        Err(e) => return Err(io::Error::from(e).into()),
    }
    Ok(File::from(
        openat(&base, "mcp", flags, Mode::empty()).map_err(io::Error::from)?,
    ))
}

#[derive(PartialEq)]
struct Existing {
    device: u64,
    inode: u64,
    text: String,
}

fn existing(dir: &File) -> Result<Option<Existing>> {
    let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
    let file = match openat(dir, NAME, flags, Mode::empty()) {
        Ok(fd) => File::from(fd),
        Err(rustix::io::Errno::NOENT) => return Ok(None),
        Err(e) => return Err(io::Error::from(e).into()),
    };
    let meta = file.metadata()?;
    const LIMIT: u64 = 1024 * 1024;
    if !meta.is_file() || meta.nlink() != 1 || meta.len() > LIMIT {
        return Err(refused());
    }
    let mut text = String::new();
    file.take(LIMIT + 1).read_to_string(&mut text)?;
    let (source, _) = text.rsplit_once(MARKER).ok_or_else(refused)?;
    if text.len() as u64 != meta.len() || packaged(source) != text {
        return Err(refused());
    }
    Ok(Some(Existing {
        device: meta.dev(),
        inode: meta.ino(),
        text,
    }))
}

pub(super) fn ensure(root: &Path) -> Result<PathBuf> {
    let _guard = lock(&INSTALL)?;
    let dir = directory(root)?;
    let target = root.join("mcp").join(NAME);
    let prior = existing(&dir)?;
    let content = packaged(SCRIPT);
    if prior.as_ref().is_some_and(|v| v.text == content) {
        return Ok(target);
    }
    let scratch = format!(".stdio-{}", uuid::Uuid::new_v4());
    let flags = OFlags::WRONLY | OFlags::CLOEXEC | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW;
    let mut file = File::from(
        openat(&dir, scratch.as_str(), flags, Mode::RUSR | Mode::WUSR).map_err(io::Error::from)?,
    );
    let result = (|| -> Result<PathBuf> {
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        if existing(&dir)? != prior {
            return Err(refused());
        }
        let rename = if prior.is_none() {
            RenameFlags::NOREPLACE
        } else {
            RenameFlags::empty()
        };
        renameat_with(&dir, scratch.as_str(), &dir, NAME, rename).map_err(io::Error::from)?;
        Ok(target)
    })();
    if result.is_err() {
        let _ = unlinkat(&dir, scratch.as_str(), AtFlags::empty());
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::symlink};

    #[test]
    fn bridge_tracks_current_root_and_replaces_only_managed_versions() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().join("profile with spaces");
        let path = ensure(&root)?;
        assert_eq!(path, root.join("mcp").join(NAME));
        assert_eq!(fs::read_to_string(&path)?, packaged(SCRIPT));
        let initial = path.metadata()?;
        assert_eq!(initial.mode() & 0o077, 0);
        assert_eq!(ensure(&root)?.metadata()?.ino(), initial.ino());
        fs::write(&path, packaged("console.log('old')"))?;
        assert_ne!(ensure(&root)?.metadata()?.ino(), initial.ino());
        assert_eq!(fs::read_to_string(&path)?, packaged(SCRIPT));
        assert_ne!(ensure(&temp.path().join("other"))?, path);
        assert_eq!(fs::read_dir(path.parent().unwrap())?.count(), 1);
        Ok(())
    }

    #[test]
    fn bridge_preserves_custom_scripts_and_refuses_linked_targets() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        let path = ensure(root)?;
        for text in [
            "custom script".to_string(),
            packaged("old").replace("old", "edited"),
        ] {
            fs::write(&path, &text)?;
            assert_eq!(ensure(root).unwrap_err().code, "ownership");
            assert_eq!(fs::read_to_string(&path)?, text);
        }
        let outside = root.join("original");
        fs::write(&outside, packaged("other"))?;
        fs::remove_file(&path)?;
        fs::hard_link(&outside, &path)?;
        assert!(ensure(root).is_err());
        fs::remove_file(&path)?;
        symlink(&outside, &path)?;
        assert!(ensure(root).is_err());
        assert_eq!(fs::read_to_string(&outside)?, packaged("other"));
        fs::remove_file(&path)?;
        fs::remove_dir(root.join("mcp"))?;
        symlink(root, root.join("mcp"))?;
        assert!(ensure(root).is_err());
        assert!(!root.join(NAME).exists());
        Ok(())
    }
}
