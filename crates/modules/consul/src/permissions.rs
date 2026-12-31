//! The original Consul initializer alone chmodded its module directory to 0777.
//! Repair only that exact first-contact case, using the verified directory handle.
use super::*;
use flyenv_core::{desktop_store, download::managed_zip::directory_entry_matches, service_files};
use flyenv_platform::paths::ServerPaths;
use std::os::unix::fs::MetadataExt;

fn changed() -> Error {
    Error::new(
        "ownership",
        "The original FlyEnv server configuration is unavailable or changed",
    )
}

fn verify_files(root: &Path, major: &str) -> Result<()> {
    let file = root.join(format!("consul-{major}.json"));
    let template = file.with_extension("default");
    desktop_store::trusted(&file)?;
    desktop_store::trusted(&template)?;
    if service_files::read_config(&template, root)?.text != document::DEFAULT {
        return Err(changed());
    }
    settings::validated(&service_files::read_config(&file, root)?.text).map_err(|_| changed())?;
    Ok(())
}

fn tighten(module: &Path, root: &Path, major: &str) -> Result<()> {
    let dir = desktop_store::open_directory(root)?;
    let matches = |mode| -> Result<()> {
        let meta = dir.metadata()?;
        if meta.mode() & 0o7777 != mode
            || meta.uid() != module.metadata()?.uid()
            || !directory_entry_matches(root, &dir)?
        {
            return Err(changed());
        }
        Ok(())
    };
    matches(0o777)?;
    for path in [
        module.join(format!("consul-{major}.json")),
        module.join(format!("desktop-consul-{major}.json.source")),
        module.join("storage.json"),
    ] {
        if path.is_symlink() || path.try_exists()? {
            return Err(changed());
        }
    }
    for entry in fs::read_dir(root)? {
        flyenv_platform::command::check_active()?;
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            desktop_store::check_tree(&entry.path())?;
        } else {
            desktop_store::trusted(&entry.path())?;
        }
    }
    verify_files(root, major)?;
    matches(0o777)?;
    dir.set_permissions(fs::Permissions::from_mode(0o755))?;
    matches(0o755)?;
    verify_files(root, major)
}

impl ConsulModule {
    pub(super) fn prepare_permissions(&self, major: &str) -> Result<()> {
        let module = &self.owner.path;
        let Some(paths) = ServerPaths::for_service_profile(module.parent().ok_or_else(changed)?)?
        else {
            return Ok(());
        };
        let root = paths.server.join("consul");
        if !root
            .symlink_metadata()
            .is_ok_and(|m| m.is_dir() && m.mode() & 0o7777 == 0o777)
        {
            return Ok(());
        }
        let bin = lock(&self.verified)?
            .iter()
            .find(|(p, v)| {
                v.major() == major
                    && **p == paths.app.join("consul").join(&v.version).join("consul")
            })
            .map(|(p, _)| p.clone())
            .ok_or_else(changed)?;
        let install = self.verified_installation(&bin)?;
        if install.major() != major
            || desktop_store::installation(module, &bin, &install.version)? != root
        {
            return Err(changed());
        }
        tighten(module, &root, major)?;
        if flyenv_core::user_config::server_directory(module)? != root {
            return Err(changed());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn change_only_the_open_original_directory_and_only_once() {
        let base = tempfile::tempdir().unwrap();
        let parent = base.path().canonicalize().unwrap();
        let root = parent.join("consul");
        let module = parent.join("private");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&module).unwrap();
        let file = root.join("consul-2.json");
        let template = file.with_extension("default");
        fs::write(&file, document::DEFAULT).unwrap();
        fs::write(&template, document::DEFAULT).unwrap();
        let set =
            |p: &Path, mode| fs::set_permissions(p, fs::Permissions::from_mode(mode)).unwrap();
        let mode = |p: &Path| fs::metadata(p).unwrap().mode() & 0o7777;
        set(&template, 0o600);
        for old in [0o700, 0o755, 0o775, 0o1777] {
            set(&root, old);
            assert!(tighten(&module, &root, "2").is_err());
            assert_eq!(mode(&root), old);
        }
        set(&root, 0o777);
        let link = parent.join("linked");
        symlink(&root, &link).unwrap();
        assert!(tighten(&module, &link, "2").is_err());
        set(&file, 0o666);
        assert!(tighten(&module, &root, "2").is_err());
        set(&file, 0o644);
        fs::write(&template, "{}").unwrap();
        assert!(tighten(&module, &root, "2").is_err());
        fs::write(&template, document::DEFAULT).unwrap();
        let receipt = module.join("desktop-consul-2.json.source");
        fs::write(&receipt, "bound").unwrap();
        assert!(tighten(&module, &root, "2").is_err());
        fs::remove_file(receipt).unwrap();
        assert_eq!(mode(&root), 0o777);
        tighten(&module, &root, "2").unwrap();
        assert_eq!(
            (mode(&root), mode(&template), mode(&file)),
            (0o755, 0o600, 0o644)
        );
        assert_eq!(fs::read_to_string(file).unwrap(), document::DEFAULT);
    }
}
