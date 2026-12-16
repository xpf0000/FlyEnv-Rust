//! NTP Server has no global command link or external discovery roots.
//! Never run an executable to obtain the version encoded in its receipt.
use super::{
    NtpModule,
    releases::{self, BIN, Publisher},
};
use flyenv_core::download::managed_zip::{Packages, Publisher as _};
use flyenv_module_api::{
    module::InstallationProvider,
    service::{Installation, InstallationScan},
};
use flyenv_shared::{Error, Result, directory_batch::DirectoryBatch, managed::ManagedDirectory};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::Ordering,
};

fn check(owner: &ManagedDirectory, bin: &Path) -> Result<String> {
    let invalid = || Error::new("selection", "Select an installed NTP Server version");
    let version = bin
        .parent()
        .and_then(Path::file_name)
        .and_then(|v| v.to_str())
        .filter(|v| releases::valid(v))
        .ok_or_else(invalid)?;
    let target = owner
        .path
        .join(Publisher::DIRECTORY)
        .join(version)
        .join(BIN);
    // Use a separate, short-lived inspector. Service operations must never
    // take the catalog lock already held by a concurrent removal.
    if bin.as_os_str() != target.as_os_str()
        || Packages::<Publisher>::default()
            .inspect_release(owner, version)?
            .is_none()
    {
        return Err(invalid());
    }
    Ok(version.to_owned())
}

impl NtpModule {
    pub(super) fn verified_version(&self, bin: &Path) -> Result<String> {
        self.check_root()?;
        check(&self.owner, bin)
    }
}

fn scan(owner: &ManagedDirectory) -> Result<InstallationScan> {
    let root = owner.create_subdirectory(Path::new(Publisher::DIRECTORY))?;
    let mut report = InstallationScan::default();
    for file in fs::read_dir(root)? {
        flyenv_platform::command::check_active()?;
        let file = file?;
        if !file.file_type()?.is_dir() || !file.file_name().to_str().is_some_and(releases::valid) {
            continue;
        }
        let install_dir = file.path();
        let bin = install_dir.join(BIN);
        let version = check(owner, &bin);
        report.record(
            Installation {
                bin,
                install_dir,
                version: String::new(),
                source: "PoC".into(),
                in_path: false,
                in_environment: false,
                aliases: Vec::new(),
                components: Default::default(),
                paths: Default::default(),
            },
            version,
        );
    }
    report
        .items
        .sort_by(|a, b| releases::descending(&a.version, &b.version));
    Ok(report)
}

impl InstallationProvider for NtpModule {
    fn command_path<'a>(&self, _: &'a Installation) -> Option<&'a Path> {
        None
    }

    fn installation_revision(&self) -> u64 {
        self.packages.revision.load(Ordering::Acquire)
    }

    fn scan(&self, _: &[PathBuf]) -> Result<Vec<Installation>> {
        self.check_root()?;
        scan(&self.owner)?.verified()
    }

    fn scan_report_in_batch(&self, _: &[PathBuf], _: &DirectoryBatch) -> Result<InstallationScan> {
        self.check_root()?;
        scan(&self.owner)
    }
}

#[cfg(test)]
pub(super) fn fixture(owner: &ManagedDirectory, version: &str, bytes: &[u8]) -> PathBuf {
    use flyenv_core::download::managed_zip::RECEIPT;
    use flyenv_platform::version_cache::Fingerprint;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    assert!(releases::valid(version));
    let dir = owner
        .create_subdirectory(&Path::new(Publisher::DIRECTORY).join(version))
        .unwrap();
    let meta = dir.metadata().unwrap();
    let bin = dir.join(BIN);
    fs::write(&bin, bytes).unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
    let receipt = serde_json::json!({
        "url": Publisher::url(version), "sha256": "ab".repeat(32),
        "directory": [meta.dev(),meta.ino()], "executable": Fingerprint::read(&bin).unwrap()
    });
    fs::write(dir.join(RECEIPT), receipt.to_string()).unwrap();
    bin
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offline_discovery_checks_exact_paths_and_preserves_independent_rows() {
        let temp = tempfile::tempdir().unwrap();
        let owner = ManagedDirectory::open(temp.path(), "ntp-server").unwrap();
        assert!(scan(&owner).unwrap().items.is_empty());
        let bin = fixture(&owner, "0.0.3", b"fixture");
        fixture(&owner, "0.0.10", b"fixture");
        let items = scan(&owner).unwrap().items;
        assert_eq!(
            items.iter().map(|i| &*i.version).collect::<Vec<_>>(),
            ["0.0.10", "0.0.3"]
        );
        assert_eq!(check(&owner, &bin).unwrap(), "0.0.3");
        assert!(check(&owner, &owner.path.join("unrelated/0.0.3").join(BIN)).is_err());
        fs::write(&bin, b"replacement").unwrap();
        assert!(check(&owner, &bin).is_err());
        let report = scan(&owner).unwrap();
        assert_eq!(report.items.len(), 1);
        assert_eq!(report.issues.len(), 1);
    }
}
