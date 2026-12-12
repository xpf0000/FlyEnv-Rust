use super::*;
use flyenv_core::{
    download::{InstallContext, Progress, Transfer, client, parse_sha256, runtime, write_verified},
    files::{checked_private_file, import_config},
};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider, service::Phase};
use flyenv_platform::command::{check_active, isolated_output};
use flyenv_shared::archive::{Format, unpack};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Write},
    os::unix::fs::MetadataExt,
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

const RECEIPT: &str = ".flyenv-install.json";
const MAX_PACKAGE: u64 = 128 * 1024 * 1024;

#[derive(Default)]
pub(super) struct Packages {
    pub revision: Arc<AtomicU64>,
    pub transfer: Arc<Transfer>,
    catalog: Mutex<BTreeMap<String, Option<Snapshot>>>,
    publisher: Arc<releases::Publisher>,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
struct Snapshot {
    root: (u64, u64),
    directory: (u64, u64),
    receipt: Fingerprint,
    bin: Fingerprint,
}

impl Snapshot {
    fn identity(&self) -> Result<String> {
        let bytes = serde_json::to_vec(self).map_err(|e| Error::new("ownership", e))?;
        Ok(format!("{:x}", Sha256::digest(bytes)))
    }
}

#[derive(Serialize, Deserialize)]
struct Receipt {
    url: String,
    sha256: String,
    directory: (u64, u64),
    executable: Fingerprint,
}

fn directory_id(dir: &Path) -> Result<(u64, u64)> {
    let meta = dir.symlink_metadata()?;
    if !meta.is_dir() || dir.canonicalize()? != dir {
        return Err(Error::new("ownership", dir.display()));
    }
    Ok((meta.dev(), meta.ino()))
}

fn snapshot(root: &Path, dir: &Path, version: &str) -> Result<Snapshot> {
    let directory = directory_id(dir)?;
    let receipt = checked_private_file(&dir.join(RECEIPT), dir)?;
    let before = Fingerprint::read(&receipt)?;
    let data: Receipt =
        serde_json::from_str(&import_config(&receipt)?).map_err(|e| Error::new("ownership", e))?;
    if data.url != releases::url(version)
        || data.directory != directory
        || parse_sha256(&format!("sha256:{}", data.sha256)).is_err()
    {
        return Err(Error::new("ownership", "Etcd installation receipt changed"));
    }
    let bin = dir.join("etcd");
    if !bin.try_exists()? {
        return Err(Error::new("ownership", "Etcd executable is missing"));
    }
    checked_private_file(&bin, dir)?;
    if Fingerprint::read(&bin)? != data.executable
        || bin.metadata()?.mode() & 0o111 == 0
        || Fingerprint::read(&receipt)? != before
    {
        return Err(Error::new(
            "ownership",
            "Etcd executable or receipt changed",
        ));
    }
    Ok(Snapshot {
        root: directory_id(root)?,
        directory,
        receipt: before,
        bin: data.executable,
    })
}

pub(super) fn owned_bin(packages: &Path, bin: &Path) -> bool {
    let Some(dir) = bin.parent() else {
        return false;
    };
    let Some(version) = dir
        .file_name()
        .and_then(|n| n.to_str())
        .and_then(|s| s.strip_prefix("etcd-"))
    else {
        return false;
    };
    dir.parent() == Some(packages)
        && releases::valid(version)
        && bin == dir.join("etcd")
        && snapshot(packages, dir, version).is_ok()
}

impl VersionProvider for EtcdModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        // Serialize cache fills. Selection and installation identity are refreshed
        // even on a disk cache hit and never inferred from a matching formula.
        let mut catalog = lock(&self.packages.catalog)?;
        let cache = self.owner.create_subdirectory(Path::new("cache"))?;
        let versions = releases::catalog(&cache)?;
        let root = self.owner.create_subdirectory(Path::new("packages"))?;
        let mut entries = BTreeMap::new();
        let mut rows = Vec::new();
        for version in versions {
            let dir = root.join(format!("etcd-{version}"));
            let (state, removal_identity) = match snapshot(&root, &dir, &version) {
                Ok(current) => {
                    let identity = current.identity()?;
                    (Some(current), Some(identity))
                }
                // Temporary I/O failure is not evidence of uninstallation. Never
                // reuse this snapshot for deletion without a fresh identity check.
                Err(e) if matches!(e.code, "permission" | "io") => {
                    (catalog.get(&version).cloned().flatten(), None)
                }
                Err(_) => (None, None),
            };
            rows.push(ReleaseInfo {
                url: releases::url(&version),
                version: version.clone(),
                installed: state.is_some(),
                removal_identity,
                managed: state.is_some(),
            });
            entries.insert(version, state);
        }
        *catalog = entries;
        Ok(rows)
    }
    fn install(&self, version: &str) -> Result<Progress> {
        if !lock(&self.packages.catalog)?.contains_key(version) {
            return Err(Error::new("catalog", "Choose a listed Etcd release"));
        }
        let packages = self.owner.create_subdirectory(Path::new("packages"))?;
        let cache = self.owner.create_subdirectory(Path::new("cache"))?;
        let destination = packages.join(format!("etcd-{version}"));
        if destination.is_symlink() {
            return Err(Error::new("ownership", destination.display()));
        }
        let roots = (directory_id(&packages)?, directory_id(&cache)?);
        let lease = self.owner.lease.clone();
        let release = version.to_owned();
        let revision = self.packages.revision.clone();
        let publisher = self.packages.publisher.clone();
        self.packages
            .transfer
            .start(version, &destination.clone(), move |ctx| {
                let _lease = lease;
                let validate = || {
                    ctx.ensure_active()?;
                    if roots != (directory_id(&packages)?, directory_id(&cache)?)
                        || destination.is_symlink()
                    {
                        return Err(Error::new(
                            "ownership",
                            "Etcd installation destination changed",
                        ));
                    }
                    Ok(())
                };
                validate()?;
                install(ctx, &release, &cache, &publisher, validate)?;
                revision.fetch_add(1, Ordering::Release);
                Ok(())
            })
    }
    fn progress(&self) -> Result<Progress> {
        self.packages.transfer.snapshot()
    }
    fn cancel(&self) -> Result<Progress> {
        self.packages.transfer.cancel()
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
        let mut catalog = lock(&self.packages.catalog)?;
        let _op = lock(&self.operation)?;
        let expected = catalog
            .get(version)
            .and_then(Option::as_ref)
            .ok_or_else(|| Error::new("ownership", "Select a managed Etcd version"))?;
        let changed = || Error::new("ownership", "Etcd installation changed since confirmation");
        if let Some(token) = identity
            && token != expected.identity()?
        {
            return Err(changed());
        }
        let warning = self.packages.transfer.while_idle(|| {
            let root = self.owner.path.join("packages");
            let dir = root.join(format!("etcd-{version}"));
            let verify = || -> Result<()> {
                check_active()?;
                if snapshot(&root, &dir, version)? != *expected {
                    return Err(changed());
                }
                Ok(())
            };
            verify()?;
            let status = self.status()?;
            let active = matches!(
                status.state,
                Phase::Starting | Phase::Running | Phase::Stopping
            ) || lock(&self.service)?.has_child();
            if active && status.bin.as_ref().is_none_or(|b| b.starts_with(&dir)) {
                let bin = dir.join("etcd");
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
            let trash = tempfile::Builder::new()
                .prefix(".uninstall-")
                .tempdir_in(&root)?;
            verify()?;
            let moved = trash.path().join("package");
            fs::rename(&dir, &moved)?;
            // Never let TempDir drop delete a replacement raced into the source path.
            let recovery = trash.keep();
            self.packages.revision.fetch_add(1, Ordering::Release);
            if !snapshot(&root, &moved, version).is_ok_and(|actual| actual == *expected) {
                return Ok(Some(format!(
                    "Installation changed. Preserved files at {}",
                    moved.display()
                )));
            }
            Ok(fs::remove_dir_all(&recovery)
                .err()
                .map(|e| format!("{}: {e}", recovery.display())))
        })?;
        catalog.insert(version.to_owned(), None);
        Ok(warning)
    }
}

// Copy a cache hit into this worker's private staging directory while
// hashing it. Never extract the mutable cache file after validating it.
fn cached_zip(ctx: &InstallContext, cache: &Path, archive: &Path, expected: &str) -> Result<bool> {
    if !cache.try_exists()? && !cache.is_symlink() {
        return Ok(false);
    }
    let root = cache
        .parent()
        .ok_or_else(|| Error::new("ownership", cache.display()))?;
    checked_private_file(cache, root)?;
    let mut source = File::open(cache)?;
    let mut file = File::create_new(archive)?;
    let mut hash = Sha256::new();
    let mut buffer = [0u8; 65536];
    let mut total = 0;
    loop {
        ctx.ensure_active()?;
        let count = source.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        total += count as u64;
        if total > MAX_PACKAGE {
            break;
        }
        hash.update(&buffer[..count]);
        file.write_all(&buffer[..count])?;
    }
    if total <= MAX_PACKAGE && format!("{:x}", hash.finalize()) == expected {
        return Ok(true);
    }
    fs::remove_file(archive)?;
    if directory_entry_matches(cache, &source)? {
        fs::remove_file(cache)?
    }
    Ok(false)
}

fn directory_entry_matches(path: &Path, file: &File) -> Result<bool> {
    let old = file.metadata()?;
    let new = path.symlink_metadata()?;
    Ok(old.ino() == new.ino() && old.dev() == new.dev())
}

fn install(
    ctx: &InstallContext,
    version: &str,
    cache: &Path,
    publisher: &releases::Publisher,
    validate: impl Fn() -> Result<()>,
) -> Result<()> {
    let staging = ctx.staging()?;
    let zip = staging.path().join("download.zip");
    let cached = cache.join(format!("etcd-{version}.zip"));
    let http = client()?;
    let rt = runtime()?;
    let (id, hash) = rt.block_on(ctx.cancellable(publisher.verified_asset(&http, version)))?;
    validate()?;
    let hit = cached_zip(ctx, &cached, &zip, &hash)?;
    ctx.metadata_source("SHA256SUMS")?;
    if !hit {
        rt.block_on(ctx.cancellable(async {
            let response = releases::asset(&http, id).await?;
            write_verified(response, &zip, MAX_PACKAGE, &[&hash], ctx).await
        }))?;
    }
    ctx.installing()?;
    let tree = unpack(&zip, &staging, Format::Zip)?;
    let root = tree.path().join(releases::folder(version));
    validate()?;
    let receipt = verify(ctx, &root, version, hash)?;
    let mut file = File::create_new(root.join(RECEIPT))?;
    serde_json::to_writer(&mut file, &receipt).map_err(|e| Error::new("receipt", e))?;
    file.sync_all()?;
    validate()?;
    if !hit && let Err(e) = fs::hard_link(&zip, &cached) {
        eprintln!("Could not retain Etcd ZIP cache: {e}");
    }
    ctx.publish(staging, &root)
}

// The shared ZIP decoder deliberately drops executable bits. Restore them
// only for the official server and its sibling command-line tools.
fn prepare_executables(root: &Path) -> Result<PathBuf> {
    let bin = checked_private_file(&root.join("etcd"), root)?;
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
    for name in ["etcdctl", "etcdutl"] {
        let file = root.join(name);
        if file.try_exists()? || file.is_symlink() {
            checked_private_file(&file, root)?;
            fs::set_permissions(file, fs::Permissions::from_mode(0o755))?;
        }
    }
    Ok(bin)
}

fn verify(ctx: &InstallContext, root: &Path, version: &str, hash: String) -> Result<Receipt> {
    let directory = directory_id(root)?;
    let bin = prepare_executables(root)?;
    let mut cmd = discovery::probe(&bin, root);
    let output = isolated_output(&mut cmd, Duration::from_secs(8), || {
        ctx.ensure_active().map_err(std::io::Error::other)
    });
    ctx.ensure_active()?;
    if discovery::parse(output?)? != version {
        return Err(Error::new(
            "version",
            "The archive reports another Etcd version",
        ));
    }
    Ok(Receipt {
        url: releases::url(version),
        sha256: hash,
        directory,
        executable: Fingerprint::read(&bin)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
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
        let bin = dir.join("etcd");
        fs::write(&bin, b"sample file identity").unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        let receipt = Receipt {
            url: releases::url("3.7.1"),
            sha256: "11".repeat(32),
            directory: directory_id(dir).unwrap(),
            executable: Fingerprint::read(&bin).unwrap(),
        };
        fs::write(dir.join(RECEIPT), serde_json::to_vec(&receipt).unwrap()).unwrap();
    }

    #[test]
    fn tools_only_or_linked_server_cannot_be_published() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        fs::write(root.join("etcdctl"), b"tool").unwrap();
        assert!(prepare_executables(&root).is_err());
        symlink("etcdctl", root.join("etcd")).unwrap();
        assert!(prepare_executables(&root).is_err());
    }

    #[test]
    fn foreign_installs_changed_identity_and_links_cannot_be_deleted() {
        let temp = tempfile::tempdir().unwrap();
        let (app, dir) = fixture(temp.path());
        let bin = dir.join("etcd");
        let foreign = temp.path().join("other");
        fs::write(&foreign, b"preserve").unwrap();
        symlink(&foreign, &bin).unwrap();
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
        symlink(&foreign, &bin).unwrap();
        assert!(app.uninstall("3.7.1").is_err());
        assert!(!app.catalog().unwrap()[0].managed);
        assert_eq!(fs::read(&foreign).unwrap(), b"preserve");
    }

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
        assert!(dir.join("etcd").exists());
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
        fs::remove_file(dir.join("etcd")).unwrap();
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
        assert!(dir.join("etcd").exists());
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
            assert!(dir.join("etcd").exists());
        }
        assert_eq!(app.uninstall_confirmed("3.7.1", Some(&next)).unwrap(), None);
        assert!(!dir.exists());
        assert!(temp.path().join("original/etcd").exists());
    }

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
