//! Ollama ships a flat set of chained dylib aliases beside executables and Metal assets.
use flyenv_core::download::managed_zip::RECEIPT;
use flyenv_platform::version_cache::Fingerprint;
use flyenv_shared::{Error, Result};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt, symlink},
    path::{Component, Path},
};

fn invalid(path: &Path) -> Error {
    Error::new(
        "archive",
        format!("Invalid Ollama package entry: {}", path.display()),
    )
}

fn dylib(path: &Path) -> bool {
    path.parent() == Some(Path::new(""))
        && path.extension().is_some_and(|ext| ext == "dylib")
        && path
            .to_str()
            .is_some_and(|s| s.starts_with("lib") && !s.contains([':', '\\']))
}

pub(super) fn unpack(
    archive: &Path,
    staging: &tempfile::TempDir,
    mut check: impl FnMut() -> Result<()>,
) -> Result<tempfile::TempDir> {
    let tree = tempfile::tempdir_in(staging.path())?;
    let mut stream = tar::Archive::new(flate2::read::GzDecoder::new(fs::File::open(archive)?));
    let mut seen = BTreeSet::new();
    let mut aliases = Vec::new();
    let mut remaining = 1536u64 * 1024 * 1024;
    let mut buffer = [0; 64 * 1024];
    for entry in stream.entries()? {
        check()?;
        let mut entry = entry?;
        let path = entry.path()?.into_owned();
        if path.as_os_str().is_empty()
            || path.to_string_lossy().contains([':', '\\'])
            || path
                .components()
                .any(|c| !matches!(c, Component::Normal(_)))
            || path.components().count() > 8
            || path == Path::new(RECEIPT)
            || seen.len() >= 4096
            || !seen.insert(path.clone())
        {
            return Err(invalid(&path));
        }
        let kind = entry.header().entry_type();
        let output = tree.path().join(&path);
        if kind.is_symlink() {
            let target = entry
                .link_name()?
                .ok_or_else(|| invalid(&path))?
                .into_owned();
            if !dylib(&path) || !dylib(&target) {
                return Err(invalid(&path));
            }
            aliases.push((output, target));
        } else if kind.is_dir() {
            fs::create_dir_all(output)?;
        } else if kind.is_file() && entry.size() <= remaining {
            fs::create_dir_all(output.parent().ok_or_else(|| invalid(&path))?)?;
            let mode = if entry.header().mode()? & 0o111 != 0 {
                0o755
            } else {
                0o644
            };
            let mut file = fs::File::options()
                .write(true)
                .create_new(true)
                .mode(mode)
                .open(output)?;
            let mut left = entry.size();
            remaining -= left;
            while left > 0 {
                check()?;
                let count = entry.read(&mut buffer)?;
                if count == 0 || count as u64 > left {
                    return Err(invalid(&path));
                }
                file.write_all(&buffer[..count])?;
                left -= count as u64;
            }
        } else {
            return Err(invalid(&path));
        }
    }
    // Delayed creation ensures no tar entry can write through a library alias.
    for (path, target) in &aliases {
        check()?;
        symlink(target, path)?;
    }
    for (path, _) in aliases {
        if !path.is_file() {
            return Err(invalid(&path));
        }
    }
    Ok(tree)
}

pub(super) fn identity(root: &Path) -> Result<String> {
    let mut tree = BTreeMap::new();
    let mut stack = vec![root.to_owned()];
    while let Some(path) = stack.pop() {
        let meta = path.symlink_metadata()?;
        let name = path.strip_prefix(root).map_err(|_| invalid(&path))?;
        if name == Path::new(RECEIPT) {
            continue;
        }
        let mut link = None;
        let mut file = None;
        if meta.is_dir() {
            for entry in fs::read_dir(&path)? {
                if stack.len() + tree.len() >= 4096 {
                    return Err(invalid(&path));
                }
                stack.push(entry?.path());
            }
        } else if meta.is_symlink() {
            let target = fs::read_link(&path)?;
            if !dylib(name) || !dylib(&target) || !path.is_file() {
                return Err(invalid(&path));
            }
            link = Some(target);
        } else if meta.is_file() && meta.nlink() == 1 {
            file = Some(Fingerprint::read(&path)?);
        } else {
            return Err(invalid(&path));
        }
        tree.insert(name.to_owned(), (meta.dev(), meta.ino(), file, link));
    }
    let bytes = serde_json::to_vec(&tree).map_err(|e| Error::new("ownership", e))?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compression, write::GzEncoder};

    fn fixture(directory: &Path, target: &str) -> Result<std::path::PathBuf> {
        let src = directory.join("ollama.tgz");
        let mut archive =
            tar::Builder::new(GzEncoder::new(fs::File::create(&src)?, Compression::fast()));
        let mut h = tar::Header::new_gnu();
        h.set_size(4);
        h.set_mode(0o755);
        h.set_cksum();
        archive.append_data(&mut h, "libx.1.dylib", &b"abcd"[..])?;
        h.set_size(0);
        h.set_entry_type(tar::EntryType::Symlink);
        archive.append_link(&mut h, "libx.dylib", target)?;
        archive.into_inner()?.finish()?;
        Ok(src)
    }

    #[test]
    fn aliases_must_resolve_inside_archive_and_cancellation_discards_tree() -> Result<()> {
        let outer = tempfile::tempdir()?;
        let stage = tempfile::tempdir_in(outer.path())?;
        for target in ["../libx.1.dylib", "libx.dylib", "libmissing.dylib"] {
            let src = fixture(outer.path(), target)?;
            assert!(unpack(&src, &stage, || Ok(())).is_err());
            assert_eq!(fs::read_dir(stage.path())?.count(), 0);
        }
        let src = fixture(outer.path(), "libx.1.dylib")?;
        let mut count = 0;
        let result = unpack(&src, &stage, || {
            count += 1;
            if count >= 2 {
                Err(Error::new("cancelled", "cancelled"))
            } else {
                Ok(())
            }
        });
        assert_eq!(result.unwrap_err().code, "cancelled");
        assert_eq!(fs::read_dir(stage.path())?.count(), 0);
        let tree = unpack(&src, &stage, || Ok(()))?;
        assert_eq!(fs::read(tree.path().join("libx.dylib"))?, b"abcd");
        let id = identity(tree.path())?;
        fs::write(tree.path().join("user-model"), "must keep")?;
        assert_ne!(id, identity(tree.path())?);
        Ok(())
    }
}
