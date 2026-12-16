use super::{BIN, SCALA};
use flyenv_core::{download::managed_zip::RECEIPT, files::checked_private_file};
use flyenv_platform::version_cache::Fingerprint;
use flyenv_shared::{Error, Result};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, os::unix::fs::MetadataExt, path::Path};

pub(super) fn verify(root: &Path, version: &str) -> Result<()> {
    for script in [
        BIN,
        "bin/kafka-run-class.sh",
        "bin/kafka-storage.sh",
        "bin/kafka-topics.sh",
    ] {
        let file = checked_private_file(&root.join(script), root)?;
        let metadata = file.metadata()?;
        if metadata.len() == 0 || metadata.mode() & 0o111 == 0 {
            return Err(Error::new(
                "archive",
                format!("Missing executable {script}"),
            ));
        }
    }
    for name in ["kafka-clients", SCALA] {
        let path = root.join(format!("libs/{name}-{version}.jar"));
        if checked_private_file(&path, root)?.metadata()?.len() == 0 {
            return Err(Error::new("archive", path.display()));
        }
    }
    Ok(())
}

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
    fn verify_scripts_and_jars_without_starting_java_and_preserve_changes() -> Result<()> {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?.join("release");
        fs::create_dir_all(root.join("bin"))?;
        fs::create_dir(root.join("libs"))?;
        for name in [
            BIN,
            "bin/kafka-run-class.sh",
            "bin/kafka-storage.sh",
            "bin/kafka-topics.sh",
        ] {
            fs::write(root.join(name), b"test")?;
            fs::set_permissions(root.join(name), fs::Permissions::from_mode(0o755))?;
        }
        assert!(verify(&root, "4.3.1").is_err());
        for stem in [SCALA, "kafka-clients"] {
            fs::write(root.join(format!("libs/{stem}-4.3.1.jar")), b"test")?;
        }
        verify(&root, "4.3.1")?;
        assert!(verify(&root, "4.2.1").is_err());
        let id = identity(&root, || Ok(()))?;
        let moved = root.with_file_name("quarantine");
        fs::rename(root, &moved)?;
        assert_eq!(identity(&moved, || Ok(()))?, id);
        fs::write(moved.join("notes"), b"user")?;
        assert_ne!(identity(&moved, || Ok(()))?, id);
        symlink("notes", moved.join("link"))?;
        assert!(identity(&moved, || Ok(())).is_err());
        Ok(())
    }
}
