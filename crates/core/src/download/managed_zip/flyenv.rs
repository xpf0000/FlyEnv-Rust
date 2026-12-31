//! The original installer had no receipt. Only publishers that specify an
//! AppDir layout can supply a confirmation for that exact directory.
use super::*;
use flyenv_platform::paths::check_profile;

pub(super) struct Desktop {
    pub directory: PathBuf,
    pub cache: PathBuf,
    pub archive: String,
}

pub(super) fn layout<P: Publisher>(
    owner: &ManagedDirectory,
    version: &str,
) -> Result<Option<Desktop>> {
    let Some((path, archive)) = P::desktop_layout(version) else {
        return Ok(None);
    };
    let Some(profile) = P::desktop_profile(&owner.path) else {
        return Ok(None);
    };
    let Some(paths) = P::desktop_paths(profile)? else {
        return Ok(None);
    };
    if !P::valid(version)
        || path.as_os_str().is_empty()
        || !path
            .components()
            .all(|p| matches!(p, std::path::Component::Normal(_)))
        || Path::new(&archive).file_name() != Some(archive.as_ref())
    {
        return Err(Error::new("ownership", "Invalid desktop release layout"));
    }
    Ok(Some(Desktop {
        directory: paths.app.join(path),
        cache: paths.server.join("cache"),
        archive,
    }))
}

impl Desktop {
    pub fn prepare(&self, owner: &ManagedDirectory) -> Result<()> {
        let root = self
            .directory
            .parent()
            .ok_or_else(|| Error::new("path", self.directory.display()))?;
        for dir in [root, &self.cache] {
            check_profile(dir)?;
            fs::create_dir_all(dir)?;
            directory_id(dir)?;
            #[cfg(windows)]
            let _ = owner;
            #[cfg(unix)]
            let meta = dir.metadata()?;
            #[cfg(unix)]
            if meta.uid() != owner.path.metadata()?.uid() || meta.mode() & 0o022 != 0 {
                return Err(Error::new("ownership", dir.display()));
            }
        }
        Ok(())
    }

    pub fn snapshot<P: Publisher>(&self, version: &str) -> Result<Snapshot> {
        let dir = &self.directory;
        let root = dir
            .parent()
            .ok_or_else(|| Error::new("path", dir.display()))?;
        snapshot_at::<P>(root, dir, dir, version)
    }
}

pub(super) fn snapshot_at<P: Publisher>(
    root: &Path,
    dir: &Path,
    original: &Path,
    version: &str,
) -> Result<Snapshot> {
    let invalid = || Error::new("ownership", dir.display());
    match dir.join(RECEIPT).symlink_metadata() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Ok(_) if P::desktop_layout(version).is_some() => {
            let mut managed = snapshot::<P>(root, dir, version)?;
            managed.original = Some(original.to_owned());
            return Ok(managed);
        }
        _ => return Err(invalid()),
    }
    let directory = directory_id(dir)?;
    let bin = checked_private_file(&dir.join(P::EXECUTABLE), dir)?;
    if !is_executable(&bin)? {
        return Err(invalid());
    }
    let resources = P::flyenv_resources(dir, version)?;
    Ok(Snapshot {
        root: directory_id(root)?,
        directory,
        receipt: None,
        original: Some(original.to_owned()),
        bin: Fingerprint::read(&bin)?,
        bundled_config: bundled_config::<P>(dir)?,
        resources,
    })
}

impl<P: Publisher> Packages<P> {
    /// Retain the private installer’s receipt rules, including when a receipt
    /// is unreadable. Never choose a discovered PATH or Homebrew binary.
    pub fn inspect_installation(
        &self,
        owner: &ManagedDirectory,
        version: &str,
    ) -> Result<Option<String>> {
        let Some(profile) = P::desktop_profile(&owner.path) else {
            return Ok(None);
        };
        if P::valid(version)
            && let Some(id) = self.inspect_release(owner, version)?
        {
            return Ok(Some(id));
        }
        let Some(paths) = P::desktop_paths(profile)? else {
            return Ok(None);
        };
        let mut catalog = lock(&self.catalog)?;
        for relative in P::flyenv_dirs(version) {
            if !relative
                .components()
                .all(|part| matches!(part, std::path::Component::Normal(_)))
            {
                return Err(Error::new("ownership", relative.display()));
            }
            let dir = paths.app.join(relative);
            if !dir.join(P::EXECUTABLE).try_exists()? {
                continue;
            }
            let root = dir
                .parent()
                .ok_or_else(|| Error::new("ownership", dir.display()))?;
            let state = snapshot_at::<P>(root, &dir, &dir, version)?;
            let id = state.identity()?;
            record_state::<P>(&mut catalog, version, Some(state));
            return Ok(Some(id));
        }
        Ok(None)
    }
}
