//! Both FlyEnv layouts encode the version in the immediate directory name.
//! Never probe the executable, scan arbitrary user directories or follow links.
use super::{
    FrpModule,
    releases::{self, Publisher},
};
use flyenv_core::download::managed_zip::{Packages, Publisher as _};
use flyenv_module_api::{
    module::InstallationProvider,
    service::{Installation, InstallationScan},
};
use flyenv_shared::{Error, Result, directory_batch::DirectoryBatch};
use std::{
    collections::BTreeSet,
    env, fs, io,
    path::{Path, PathBuf},
    sync::atomic::Ordering,
};

fn external(dir: &Path, bin: &Path) -> bool {
    bin.starts_with(dir) && bin.is_file() && bin.canonicalize().ok().as_deref() == Some(bin)
}

impl<const CLIENT: bool> FrpModule<CLIENT> {
    fn legacy_roots(&self) -> BTreeSet<PathBuf> {
        if let Some(profile) = self.owner.path.parent()
            && let Ok(Some(paths)) = flyenv_platform::paths::ServerPaths::for_profile(profile)
        {
            return BTreeSet::from([paths.app.join(Publisher::<CLIENT>::BIN)]);
        }
        let mut roots = BTreeSet::from([self.owner.path.with_file_name("app")]);
        if let Some(base) = env::var_os("FLYENV_DATA_ROOT")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
        {
            roots.insert(base.join("app"));
        }
        if let Some(home) = env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
        {
            for root in ["Library/PhpWebStudy/app", "Library/FlyEnv/app"] {
                roots.insert(home.join(root));
            }
        }
        roots
            .into_iter()
            .map(|root| root.join(Publisher::<CLIENT>::BIN))
            .collect()
    }

    pub(super) fn external_installed(&self, value: &str) -> bool {
        releases::version(value)
            && self
                .legacy_roots()
                .iter()
                .any(|root| external(root, &root.join(value).join(Publisher::<CLIENT>::BIN)))
    }

    pub(super) fn verified_version(&self, bin: &Path) -> Result<String> {
        self.check_root()?;
        let invalid = || Error::new("selection", "Select an installed FRP version");
        let value = bin
            .parent()
            .and_then(Path::file_name)
            .and_then(|v| v.to_str())
            .filter(|v| releases::version(v))
            .ok_or_else(invalid)?;
        let suffix = Path::new(value).join(Publisher::<CLIENT>::BIN);
        let root = self.owner.path.join(Publisher::<CLIENT>::DIRECTORY);
        if bin.as_os_str() == root.join(&suffix).as_os_str() {
            // Independent inspector avoids taking the removal worker's catalog lock.
            if Packages::<Publisher<CLIENT>>::default()
                .inspect_release(&self.owner, value)?
                .is_some()
            {
                return Ok(value.into());
            }
        } else if self
            .legacy_roots()
            .iter()
            .any(|app| bin.as_os_str() == app.join(&suffix).as_os_str() && external(app, bin))
        {
            return Ok(value.into());
        }
        Err(invalid())
    }

    fn installations_report(&self) -> Result<InstallationScan> {
        self.check_root()?;
        let mut report = InstallationScan::default();
        let managed = self.owner.path.join(Publisher::<CLIENT>::DIRECTORY);
        for root in std::iter::once(managed.clone()).chain(self.legacy_roots()) {
            let entries = match fs::read_dir(&root) {
                Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
                other => other?,
            };
            if root.canonicalize()? != root {
                return Err(Error::new("ownership", root.display()));
            }
            for entry in entries {
                flyenv_platform::command::check_active()?;
                let entry = entry?;
                if !entry.file_type()?.is_dir()
                    || !entry.file_name().to_str().is_some_and(releases::version)
                {
                    continue;
                }
                let install_dir = entry.path();
                let bin = install_dir.join(Publisher::<CLIENT>::BIN);
                if root != managed && !external(&root, &bin) {
                    continue;
                }
                let version = self.verified_version(&bin);
                report.record(
                    Installation {
                        bin,
                        install_dir,
                        version: String::new(),
                        source: if root == managed { "PoC" } else { "FlyEnv" }.into(),
                        in_path: false,
                        in_environment: false,
                        aliases: vec![],
                        paths: Default::default(),
                        components: Default::default(),
                    },
                    version,
                );
            }
        }
        report
            .items
            .sort_by(|a, b| releases::descending(&a.version, &b.version));
        Ok(report)
    }
}

impl<const CLIENT: bool> InstallationProvider for FrpModule<CLIENT> {
    fn command_path<'a>(&self, _: &'a Installation) -> Option<&'a Path> {
        None
    }
    fn installation_revision(&self) -> u64 {
        self.packages.revision.load(Ordering::Acquire)
    }
    fn scan(&self, _: &[PathBuf]) -> Result<Vec<Installation>> {
        self.installations_report()?.verified()
    }
    fn scan_report_in_batch(&self, _: &[PathBuf], _: &DirectoryBatch) -> Result<InstallationScan> {
        self.installations_report()
    }
}

#[cfg(test)]
pub(super) fn fixture<const CLIENT: bool>(
    owner: &flyenv_shared::managed::ManagedDirectory,
    value: &str,
    bytes: &[u8],
) -> Result<PathBuf> {
    use flyenv_core::download::managed_zip::RECEIPT;
    use flyenv_platform::version_cache::Fingerprint;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    assert!(releases::stable(value));
    let dir = owner.create_subdirectory(&Path::new(Publisher::<CLIENT>::DIRECTORY).join(value))?;
    let meta = dir.metadata()?;
    let bin = dir.join(Publisher::<CLIENT>::BIN);
    fs::write(&bin, bytes)?;
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
    let receipt = serde_json::json!({
        "url": Publisher::<CLIENT>::url(value), "sha256":"ab".repeat(32),
        "directory":[meta.dev(),meta.ino()], "executable":Fingerprint::read(&bin)?
    });
    fs::write(dir.join(RECEIPT), receipt.to_string())?;
    Ok(bin)
}

#[cfg(test)]
mod tests;
