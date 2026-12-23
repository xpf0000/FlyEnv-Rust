use flyenv_core::download::managed_zip::RECEIPT;
use flyenv_platform::version_cache::Fingerprint;
use flyenv_shared::{Error, Result};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, os::unix::fs::MetadataExt, path::Path};

// Fingerprint every published entry, including the distribution config,
// examples and notices. The path is relative so a quarantine rename can be
// checked again without invalidating an otherwise untouched installation.
pub(super) fn identity(root: &Path, mut active: impl FnMut() -> Result<()>) -> Result<String> {
    let invalid = || Error::new("ownership", root.display());
    let mut entries = BTreeMap::new();
    let mut todo = vec![root.to_owned()];
    while let Some(path) = todo.pop() {
        active()?;
        let relative = path.strip_prefix(root).map_err(|_| invalid())?;
        if relative == Path::new(RECEIPT) {
            continue;
        }
        let meta = path.symlink_metadata()?;
        let fingerprint = if meta.is_dir() {
            for item in fs::read_dir(&path)? {
                if entries.len() + todo.len() >= 10_000 {
                    return Err(invalid());
                }
                todo.push(item?.path());
            }
            None
        } else if meta.is_file() && meta.nlink() == 1 {
            Some(Fingerprint::read(&path)?)
        } else {
            return Err(invalid());
        };
        entries.insert(relative.to_owned(), (meta.dev(), meta.ino(), fingerprint));
    }
    let bytes = serde_json::to_vec(&entries).map_err(|e| Error::new("ownership", e))?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distribution_identity_preserves_changes() -> Result<()> {
        use std::os::unix::fs::symlink;
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?.join("release");
        fs::create_dir_all(&root)?;
        let id = identity(&root, || Ok(()))?;
        let moved = root.with_file_name("quarantine");
        fs::rename(&root, &moved)?;
        assert_eq!(identity(&moved, || Ok(()))?, id);
        fs::write(moved.join("notes"), b"user")?;
        assert_ne!(identity(&moved, || Ok(()))?, id);
        symlink("notes", moved.join("link"))?;
        assert!(identity(&moved, || Ok(())).is_err());
        Ok(())
    }
}
