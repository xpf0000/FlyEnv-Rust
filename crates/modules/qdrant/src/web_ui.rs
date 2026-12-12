//! The separately published dashboard is optional. Its failure must not undo
//! a verified server installation or prevent the database from serving clients.
use super::*;
use flyenv_core::{
    download::{InstallContext, client, network, read_bounded, request_io},
    files::checked_private_file,
};
use flyenv_shared::archive::{Format, unpack};
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    time::Duration,
};

const NAME: &str = "qdrant-web-ui-v0.2.13.zip";
const URL: &str =
    "https://github.com/qdrant/qdrant-web-ui/releases/download/v0.2.13/dist-qdrant.zip";
// GitHub release v0.2.13, asset 437336681.
const SHA256: &str = "46bb39569f46dd578a8060e91ce972e4feb92f1b2439fc4e63b1909e055914b7";
const LIMIT: usize = 16 * 1024 * 1024;

fn valid(bytes: &[u8]) -> bool {
    format!("{:x}", Sha256::digest(bytes)) == SHA256
}

async fn fetch() -> Result<Vec<u8>> {
    let response = client()?
        .get(URL)
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|e| network(e.without_url()))?;
    let bytes = read_bounded(
        response,
        LIMIT,
        Error::new("size", "Qdrant dashboard download too large"),
    )
    .await
    .map_err(|_| Error::new("network", "Could not read the Qdrant dashboard archive"))?;
    if !valid(&bytes) {
        return Err(Error::new("checksum", "Qdrant dashboard SHA-256 mismatch"));
    }
    Ok(bytes)
}

fn archive(cache: &Path, transfer: Option<&InstallContext>) -> Result<Vec<u8>> {
    let path = cache.join(NAME);
    let previous = if path.try_exists()? || path.is_symlink() {
        checked_private_file(&path, cache)?;
        let id = Fingerprint::read(&path)?;
        let mut bytes = Vec::new();
        fs::File::open(&path)?
            .take((LIMIT + 1) as u64)
            .read_to_end(&mut bytes)?;
        if valid(&bytes) {
            return Ok(bytes);
        }
        Some(id)
    } else {
        None
    };
    let bytes = match transfer {
        Some(ctx) => request_io(ctx.cancellable(fetch()))?,
        None => request_io(fetch())?,
    };
    let mut tmp = tempfile::NamedTempFile::new_in(cache)?;
    tmp.write_all(&bytes)?;
    if let Some(id) = previous {
        if Fingerprint::read(&path)? != id {
            return Err(Error::new("conflict", "Qdrant dashboard cache changed"));
        }
        tmp.persist(path).map_err(|e| e.error)?;
    } else if let Err(err) = tmp.persist_noclobber(path)
        && err.error.kind() != std::io::ErrorKind::AlreadyExists
    {
        return Err(err.error.into());
    }
    Ok(bytes)
}

fn present(dir: &Path, root: &Path) -> Result<bool> {
    if dir.is_symlink() {
        return Err(Error::new(
            "ownership",
            "Refusing a linked Qdrant dashboard",
        ));
    }
    if !dir.try_exists()? || fs::read_dir(dir)?.next().is_none() {
        return Ok(false);
    }
    let index = dir.join("index.html");
    if !index.is_symlink() && !index.try_exists()? && dir.join("manifest.json").is_file() {
        storage::inspect_links(dir)?;
        return Ok(false);
    }
    let index = checked_private_file(&index, root)?;
    storage::inspect_links(dir)?;
    if index.metadata()?.len() == 0 {
        return Err(Error::new("missing", "Empty Qdrant dashboard"));
    }
    Ok(true)
}

// An interrupted extraction may leave the official files without the entry
// page. Restore just that file when every remaining path and byte matches.
fn restore_index(dir: &Path, dist: &Path) -> Result<()> {
    let changed = || Error::new("ownership", "Unrecognized files in Qdrant dashboard");
    let names = |p: &Path| {
        fs::read_dir(p)?
            .map(|entry| entry.map(|e| e.file_name()))
            .collect::<std::io::Result<std::collections::BTreeSet<_>>>()
    };
    let mut stack = vec![(dir.to_owned(), dist.to_owned())];
    while let Some((installed, official)) = stack.pop() {
        let mut expected = names(&official)?;
        if installed == dir {
            expected.remove(std::ffi::OsStr::new("index.html"));
        }
        if names(&installed)? != expected {
            return Err(changed());
        }
        for name in expected {
            flyenv_platform::command::check_active()?;
            let file = installed.join(&name);
            let original = official.join(&name);
            if original.is_dir() {
                if !file.symlink_metadata()?.is_dir() {
                    return Err(changed());
                }
                stack.push((file, original));
            } else {
                checked_private_file(&file, dir)?;
                if file.metadata()?.len() != original.metadata()?.len()
                    || fs::read(file)? != fs::read(original)?
                {
                    return Err(changed());
                }
            }
        }
    }
    if dir.canonicalize()? != dir {
        return Err(changed());
    }
    fs::hard_link(dist.join("index.html"), dir.join("index.html"))?;
    Ok(())
}

pub(super) fn repair(bin: &Path, cache: &Path, transfer: Option<&InstallContext>) -> Result<()> {
    let root = installation_dir(bin)?;
    let dir = static_dir(bin)?;
    let already_present = || -> Result<bool> {
        if transfer.is_some() && (dir.is_symlink() || dir.try_exists()?) {
            // An installer can only claim assets it just extracted itself.
            return Err(Error::new(
                "ownership",
                "Unexpected Qdrant dashboard during installation",
            ));
        }
        present(&dir, root)
    };
    if already_present()? {
        return Ok(());
    }
    let original = Fingerprint::read(bin)?;
    let active = || -> Result<()> {
        flyenv_platform::command::check_active()?;
        if let Some(ctx) = transfer {
            ctx.ensure_active()?;
        }
        if bin.canonicalize()? != bin || Fingerprint::read(bin)? != original {
            return Err(Error::new(
                "ownership",
                "Qdrant installation changed during Web UI repair",
            ));
        }
        Ok(())
    };
    let bytes = archive(cache, transfer)?;
    active()?;
    // Stage on the same volume as the installation. Never unpack directly over
    // an existing directory or remove files belonging to the user's installation.
    let stage = tempfile::Builder::new()
        .prefix(".qdrant-web-ui-")
        .tempdir_in(root)?;
    let zip = stage.path().join(NAME);
    fs::write(&zip, bytes)?;
    let tree = unpack(&zip, &stage, Format::Zip)?;
    let dist = tree.path().join("dist");
    if !present(&dist, tree.path())? {
        return Err(Error::new(
            "archive",
            "Missing Qdrant dashboard dist/index.html",
        ));
    }
    active()?;
    if !already_present()? {
        if dir.try_exists()? && fs::read_dir(&dir)?.next().is_some() {
            restore_index(&dir, &dist)?;
        } else {
            fs::rename(&dist, &dir)?;
        }
    }
    Ok(())
}
impl QdrantModule {
    pub(super) fn ensure_web_ui(&self, bin: &Path) -> Result<()> {
        repair(
            bin,
            &self.owner.create_subdirectory(Path::new("cache"))?,
            None,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_replace_existing_files_or_linked_assets() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let bin = root.join("qdrant");
        let web = root.join("static");
        fs::create_dir(&web).unwrap();
        fs::write(&bin, "private").unwrap();
        fs::write(web.join("other"), "keep").unwrap();
        assert!(repair(&bin, &root, None).is_err());
        assert_eq!(fs::read(web.join("other")).unwrap(), b"keep");
        std::os::unix::fs::symlink(&bin, web.join("index.html")).unwrap();
        assert!(repair(&bin, &root, None).is_err());
        assert_eq!(fs::read(&bin).unwrap(), b"private");
    }
    #[test]
    #[ignore = "requires the unmodified v0.2.13 dashboard ZIP in FLYENV_QDRANT_WEB_UI"]
    fn repairs_missing_or_empty_dashboard_from_the_pinned_archive() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let cache = root.join("cache");
        fs::create_dir(&cache).unwrap();
        let bytes = fs::read(std::env::var_os("FLYENV_QDRANT_WEB_UI").unwrap()).unwrap();
        assert!(valid(&bytes));
        fs::write(cache.join(NAME), bytes).unwrap();
        let bin = root.join("qdrant");
        fs::write(&bin, "private").unwrap();
        for empty in [false, true] {
            if empty {
                fs::create_dir(root.join("static")).unwrap();
            }
            repair(&bin, &cache, None).unwrap();
            let index = root.join("static/index.html");
            let before = Fingerprint::read(&index).unwrap();
            repair(&bin, &cache, None).unwrap();
            assert!(Fingerprint::read(&index).unwrap() == before);
            let html = fs::read(&index).unwrap();
            fs::remove_file(&index).unwrap();
            if empty {
                let unknown = root.join("static/custom");
                fs::write(&unknown, "keep").unwrap();
                assert!(repair(&bin, &cache, None).is_err());
                assert!(!index.exists());
                fs::remove_file(unknown).unwrap();
            }
            repair(&bin, &cache, None).unwrap();
            assert_eq!(fs::read(&index).unwrap(), html);
            assert_eq!(fs::read_dir(&root).unwrap().count(), 3);
            fs::rename(root.join("static"), cache.join(empty.to_string())).unwrap();
        }
    }
}
