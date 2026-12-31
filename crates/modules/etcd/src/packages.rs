use super::*;
use flyenv_core::download::managed_zip::Publisher as _;
use flyenv_core::{
    download::{InstallContext, Progress, managed_zip},
    service_files::checked_private_file,
};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider, service::Phase};

pub(super) type Packages = managed_zip::Packages<releases::Publisher>;
pub(super) fn owned_bin(packages: &Path, bin: &Path) -> bool {
    Packages::owned_bin(packages, bin)
}

impl VersionProvider for EtcdModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        self.packages.catalog(&self.owner)
    }
    fn removal_identity(&self, version: &str) -> Result<Option<String>> {
        self.packages.removal_identity(&self.owner, version)
    }
    fn install(&self, version: &str) -> Result<Progress> {
        self.packages.install(&self.owner, version)
    }
    fn progress(&self) -> Result<Progress> {
        self.packages.transfer_for(None)?.snapshot()
    }
    fn progress_for(&self, version: &str) -> Result<Progress> {
        self.packages.transfer_for(Some(version))?.snapshot()
    }
    fn cancel(&self) -> Result<Progress> {
        self.packages.transfer_for(None)?.cancel()
    }
    fn requires_delete_phrase(&self) -> bool {
        true
    }
    fn uninstall(&self, version: &str) -> Result<()> {
        if let Some(warning) = self.remove_package(version, None)? {
            return Err(Error::new("cleanup", warning));
        }
        Ok(())
    }
    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let identity = identity
            .ok_or_else(|| Error::new("ownership", "Refresh the Etcd version before removal"))?;
        self.remove_package(version, Some(identity))
    }
}

impl EtcdModule {
    fn remove_package(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        use flyenv_module_api::service::ServiceAction;
        self.packages.remove(
            &self.owner,
            &self.operation,
            version,
            identity,
            |dir, verify| {
                let status = self.status()?;
                let active = matches!(
                    status.state,
                    Phase::Starting | Phase::Running | Phase::Stopping
                ) || lock(&self.service)?.has_child();
                if active && status.bin.as_ref().is_none_or(|b| b.starts_with(dir)) {
                    let bin = dir.join(releases::Publisher::EXECUTABLE);
                    if identity.is_none()
                        || status.bin.as_ref() != Some(&bin)
                        || status.state != Phase::Running
                    {
                        return Err(Error::new(
                            "running",
                            "Stop this Etcd member before uninstalling",
                        ));
                    }
                    self.verify_active_owner(ServiceAction::Stop, Some(&bin))?;
                    verify()?;
                    self.stop(ServiceAction::Stop)?;
                    if lock(&self.service)?.has_child() {
                        return Err(Error::new("running", "Etcd is still running"));
                    }
                }
                Ok(())
            },
        )
    }
}

impl managed_zip::Publisher for releases::Publisher {
    const BIN: &'static str = "etcd";
    #[cfg(windows)]
    const EXECUTABLE: &'static str = "etcd.exe";
    // The desktop cache name ends in .zip even for the upstream Linux tarball.
    #[cfg(target_os = "linux")]
    const ARCHIVE: (flyenv_shared::archive::Format, &'static str) =
        (flyenv_shared::archive::Format::TarGz, "zip");
    const CACHED_ARCHIVE_PROGRESS: bool = true;
    const NATIVE_DESKTOP_LAYOUT: bool = true;
    const INSTALLED_ROW_REMOVAL: bool = cfg!(windows);

    fn desktop_layout(version: &str) -> Option<(PathBuf, String)> {
        Some((
            Path::new("etcd").join(version),
            format!("etcd-{version}.zip"),
        ))
    }

    fn url(version: &str) -> String {
        releases::url(version)
    }
    fn valid(version: &str) -> bool {
        releases::valid(version)
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        releases::catalog(cache)
    }

    fn root(tree: &Path, version: &str) -> PathBuf {
        tree.join(releases::folder(version))
    }
    fn check_removal(root: &Path) -> Result<()> {
        // Existing desktop installations can contain a member database next to etcd.
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            if entry.path().extension().is_some_and(|ext| ext == "etcd")
                || entry.path().join("member/snap").exists()
            {
                return Err(Error::new(
                    "ownership",
                    format!("Preserve etcd member data at {}", entry.path().display()),
                ));
            }
        }
        Ok(())
    }
    fn verify(_ctx: &InstallContext, root: &Path, _version: &str) -> Result<()> {
        prepare_executables(root).map(|_| ())
    }
}

// The shared ZIP decoder deliberately drops executable bits. Restore them
// only for the official server and its sibling command-line tools.
fn prepare_executables(root: &Path) -> Result<PathBuf> {
    let bin = checked_private_file(&root.join(releases::Publisher::EXECUTABLE), root)?;
    #[cfg(unix)]
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
    for name in ["etcdctl", "etcdutl"] {
        let file = root.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        if file.try_exists()? || file.is_symlink() {
            checked_private_file(&file, root)?;
            #[cfg(unix)]
            fs::set_permissions(file, fs::Permissions::from_mode(0o755))?;
        }
    }
    Ok(bin)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::os::unix::fs::symlink;

    fn fixture(home: &Path) -> (EtcdModule, PathBuf) {
        let app = EtcdModule::new(
            home,
            Arc::new(VersionCache::new(home.join("versions"))),
            Default::default(),
        )
        .unwrap();
        let cache = app.owner.create_subdirectory(Path::new("cache")).unwrap();
        fs::write(cache.join(releases::CACHE), br#"["3.7.1"]"#).unwrap();
        let dir = app
            .owner
            .create_subdirectory(Path::new("packages/etcd-3.7.1"))
            .unwrap();
        (app, dir)
    }

    fn write_receipt(dir: &Path) {
        let bin = dir.join(releases::Publisher::EXECUTABLE);
        fs::write(&bin, b"sample file identity").unwrap();
        #[cfg(unix)]
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;
        #[cfg(unix)]
        let directory = {
            let meta = dir.metadata().unwrap();
            (meta.dev(), meta.ino())
        };
        #[cfg(windows)]
        let directory = flyenv_platform::windows_private::directory_index(&dir).unwrap();
        let receipt = serde_json::json!({
            "url": releases::url("3.7.1"),
            "sha256": "11".repeat(32),
            "directory": directory,
            "executable": Fingerprint::read(&bin).unwrap(),
        });
        fs::write(
            dir.join(".flyenv-install.json"),
            serde_json::to_vec(&receipt).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn tools_only_or_linked_server_cannot_be_published() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let tool = root.join(format!("etcdctl{}", std::env::consts::EXE_SUFFIX));
        fs::write(&tool, b"tool").unwrap();
        assert!(prepare_executables(&root).is_err());
        #[cfg(unix)]
        symlink("etcdctl", root.join(releases::Publisher::EXECUTABLE)).unwrap();
        #[cfg(windows)]
        fs::hard_link(&tool, root.join(releases::Publisher::EXECUTABLE)).unwrap();
        assert!(prepare_executables(&root).is_err());
    }

    #[test]
    fn foreign_installs_changed_identity_and_links_cannot_be_deleted() {
        let temp = tempfile::tempdir().unwrap();
        let (app, dir) = fixture(temp.path());
        let bin = dir.join(releases::Publisher::EXECUTABLE);
        let foreign = temp.path().join("other");
        fs::write(&foreign, b"preserve").unwrap();
        #[cfg(unix)]
        symlink(&foreign, &bin).unwrap();
        #[cfg(windows)]
        fs::hard_link(&foreign, &bin).unwrap();
        let row = app.catalog().unwrap().pop().unwrap();
        assert!(!row.installed && !row.managed);
        assert!(app.install("3.7.1").is_err());
        assert!(app.uninstall("3.7.1").is_err());
        fs::remove_file(&bin).unwrap();
        write_receipt(&dir);
        assert!(app.catalog().unwrap()[0].installed);
        fs::rename(&dir, temp.path().join("former")).unwrap();
        fs::create_dir(&dir).unwrap();
        write_receipt(&dir);
        assert!(app.uninstall("3.7.1").is_err());
        assert!(app.catalog().unwrap()[0].installed);
        fs::remove_file(&bin).unwrap();
        #[cfg(unix)]
        symlink(&foreign, &bin).unwrap();
        #[cfg(windows)]
        fs::hard_link(&foreign, &bin).unwrap();
        assert!(app.uninstall("3.7.1").is_err());
        assert!(!app.catalog().unwrap()[0].managed);
        assert_eq!(fs::read(&foreign).unwrap(), b"preserve");
    }

    #[cfg(unix)]
    #[test]
    fn one_unreadable_directory_does_not_clear_or_block_other_rows() {
        let temp = tempfile::tempdir().unwrap();
        let (app, dir) = fixture(temp.path());
        write_receipt(&dir);
        assert!(app.catalog().unwrap()[0].installed);
        let second = dir.with_file_name("etcd-3.7.2");
        fs::create_dir(&second).unwrap();
        fs::write(
            app.owner.path.join("cache").join(releases::CACHE),
            br#"["3.7.2","3.7.1"]"#,
        )
        .unwrap();
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o000)).unwrap();
        let result = app.catalog();
        let removal = app.uninstall("3.7.1");
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
        assert!(removal.is_err());
        let rows = result.unwrap();
        assert!(!rows[0].installed && rows[1].installed);
        assert!(rows[1].removal_identity.is_none());
        assert!(dir.join(releases::Publisher::EXECUTABLE).exists());
    }

    #[test]
    fn missing_binary_rechecked_before_deletion_and_member_data_survives() {
        let temp = tempfile::tempdir().unwrap();
        let (app, dir) = fixture(temp.path());
        let profile = app
            .owner
            .create_subdirectory(Path::new("profiles/3.7.1/data"))
            .unwrap();
        fs::write(profile.join("member-data"), b"saved").unwrap();
        write_receipt(&dir);
        assert!(app.catalog().unwrap()[0].installed);
        fs::remove_file(dir.join(releases::Publisher::EXECUTABLE)).unwrap();
        assert!(app.uninstall("3.7.1").is_err());
        let row = app.catalog().unwrap().pop().unwrap();
        assert!(!row.installed && !row.managed && row.removal_identity.is_none());
        assert!(app.uninstall("3.7.1").is_err());
        assert_eq!(app.installation_revision(), 0);
        assert_eq!(fs::read(profile.join("member-data")).unwrap(), b"saved");
        assert!(dir.is_dir());
    }

    #[test]
    fn replacing_only_the_root_invalidates_the_confirmation() {
        let temp = tempfile::tempdir().unwrap();
        let (app, dir) = fixture(temp.path());
        write_receipt(&dir);
        let token = app.catalog().unwrap().remove(0).removal_identity.unwrap();
        let root = dir.parent().unwrap();
        let former = temp.path().join("former");
        fs::rename(root, &former).unwrap();
        fs::create_dir(root).unwrap();
        fs::rename(former.join("etcd-3.7.1"), &dir).unwrap();
        assert!(app.uninstall_confirmed("3.7.1", Some(&token)).is_err());
        assert!(app.catalog().unwrap()[0].installed);
        assert!(app.uninstall_confirmed("3.7.1", Some(&token)).is_err());
        assert!(dir.join(releases::Publisher::EXECUTABLE).exists());
    }

    #[test]
    fn refreshed_replacement_does_not_inherit_the_open_confirmation() {
        let temp = tempfile::tempdir().unwrap();
        let (app, dir) = fixture(temp.path());
        write_receipt(&dir);
        let original = app.catalog().unwrap().remove(0).removal_identity.unwrap();
        fs::rename(&dir, temp.path().join("original")).unwrap();
        fs::create_dir(&dir).unwrap();
        write_receipt(&dir);
        let next = app.catalog().unwrap().remove(0).removal_identity.unwrap();
        assert_ne!(original, next);
        for stale in [None, Some(original.as_str())] {
            assert_eq!(
                app.uninstall_confirmed("3.7.1", stale).unwrap_err().code,
                "ownership"
            );
            assert!(dir.join(releases::Publisher::EXECUTABLE).exists());
        }
        assert_eq!(app.uninstall_confirmed("3.7.1", Some(&next)).unwrap(), None);
        assert!(!dir.exists());
        assert!(
            temp.path()
                .join("original")
                .join(releases::Publisher::EXECUTABLE)
                .exists()
        );
    }

    #[cfg(unix)]
    #[test]
    fn failed_cleanup_reports_the_remaining_directory_without_replaying_delete() {
        let temp = tempfile::tempdir().unwrap();
        let (app, dir) = fixture(temp.path());
        write_receipt(&dir);
        let token = app.catalog().unwrap().remove(0).removal_identity.unwrap();
        let locked = dir.join("locked");
        fs::create_dir(&locked).unwrap();
        fs::write(locked.join("file"), "data").unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o500)).unwrap();
        let warning = app
            .uninstall_confirmed("3.7.1", Some(&token))
            .unwrap()
            .unwrap();
        let recovery = fs::read_dir(dir.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| p.join("package/locked").exists())
            .unwrap();
        fs::set_permissions(
            recovery.join("package/locked"),
            fs::Permissions::from_mode(0o700),
        )
        .unwrap();
        assert!(warning.contains(recovery.to_str().unwrap()));
        assert!(!dir.exists());
        assert_eq!(app.installation_revision(), 1);
        assert!(!app.catalog().unwrap()[0].installed);
        assert!(app.uninstall_confirmed("3.7.1", Some(&token)).is_err());
    }

    #[test]
    fn cancelling_an_admitted_transfer_cleans_staging_and_releases_ownership() {
        let temp = tempfile::tempdir().unwrap();
        let (app, dir) = fixture(temp.path());
        fs::remove_dir(&dir).unwrap();
        app.catalog().unwrap();
        app.install("3.7.1").unwrap();
        app.cancel().unwrap();
        app.shutdown().unwrap();
        assert_eq!(
            app.progress().unwrap().state,
            flyenv_core::download::TransferState::Cancelled
        );
        assert_eq!(app.installation_revision(), 0);
        assert_eq!(dir.parent().unwrap().read_dir().unwrap().count(), 0);
        drop(app);
        let (_, dir) = fixture(temp.path());
        assert!(dir.exists());
    }
}
