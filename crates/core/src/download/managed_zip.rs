//! Transfer lifecycle for module-owned macOS release archives.
//! A module supplies the release URL, archive layout and stop policy.
mod flyenv;
use super::{InstallContext, Progress, Transfer, client, http::write_archive, network, runtime};
use crate::files::{checked_private_file, import_config};
use flyenv_module_api::download::ReleaseInfo;
use flyenv_platform::{command::check_active, version_cache::Fingerprint};
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack},
    lock,
    managed::ManagedDirectory,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{Read, Write},
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

pub trait Publisher: Default + Send + Sync + 'static {
    const BIN: &'static str;
    const EXECUTABLE: &'static str = Self::BIN;
    /// An additional executable needed for a complete installation. The primary
    /// executable and receipt remain the identity for removing incomplete installs.
    const INSTALL_MARKER: Option<&'static str> = None;
    const MAX_PACKAGE: u64 = 128 * 1024 * 1024;
    const DIRECTORY: &'static str = "packages";
    const STAGING_MARKER: Option<&'static str> = None;
    fn dirname(version: &str) -> String {
        format!("{}-{version}", Self::BIN)
    }
    fn extract(
        _ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        _version: &str,
    ) -> Result<tempfile::TempDir> {
        unpack(archive, staging, Self::ARCHIVE.0)
    }
    const ARCHIVE: (Format, &'static str) = (Format::Zip, "zip");
    /// A bundled sample may have become user configuration since installation.
    const BUNDLED_CONFIG: Option<&'static str> = None;
    fn seed_cache(
        &self,
        _ctx: &InstallContext,
        _version: &str,
        _cache: &Path,
        _archive: &Path,
    ) -> Result<()> {
        Ok(())
    }
    fn retry_invalid_cache(&self, _version: &str, _error: &Error) -> bool {
        true
    }
    /// Releases whose original installer already verifies publisher metadata
    /// can own that specialized transfer and return its observed SHA-256.
    fn download_archive(
        _ctx: &InstallContext,
        _version: &str,
        _cache: &Path,
        _archive: &Path,
    ) -> Option<Result<String>> {
        None
    }
    fn url(version: &str) -> String;
    fn urls(version: &str) -> Vec<String> {
        vec![Self::url(version)]
    }
    fn catalog(cache: &Path) -> Result<Vec<String>>;
    fn valid(version: &str) -> bool;
    fn flyenv_dirs(_version: &str) -> Vec<PathBuf> {
        Vec::new()
    }
    fn flyenv_resources(_dir: &Path, _version: &str) -> Result<Option<String>> {
        Ok(None)
    }
    fn root(tree: &Path, version: &str) -> PathBuf;
    fn verify(_ctx: &InstallContext, _root: &Path, _version: &str) -> Result<()> {
        Ok(())
    }
    /// Optional resources belong to this private staging tree. Their failure
    /// must not undo a successful executable verification.
    fn prepare(_ctx: &InstallContext, _bin: &Path, _cache: &Path) -> Result<Option<String>> {
        Ok(None)
    }
    fn check_resources(_root: &Path, _identity: Option<&str>) -> Result<()> {
        Ok(())
    }
    /// Some publishers ship a closed set of files. Preserve additions in that tree.
    fn check_removal(_root: &Path) -> Result<()> {
        Ok(())
    }
}

pub const RECEIPT: &str = ".flyenv-install.json";

#[derive(Default)]
pub struct Packages<P: Publisher> {
    pub revision: Arc<AtomicU64>,
    pub transfer: Arc<Transfer>,
    catalog: Mutex<BTreeMap<String, Option<Snapshot>>>,
    publisher: Arc<P>,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
struct Snapshot {
    root: (u64, u64),
    directory: (u64, u64),
    receipt: Option<Fingerprint>,
    #[serde(skip_serializing_if = "Option::is_none")]
    original: Option<PathBuf>,
    bin: Fingerprint,
    #[serde(skip_serializing_if = "Option::is_none")]
    bundled_config: Option<Fingerprint>,
    #[serde(skip_serializing_if = "Option::is_none")]
    resources: Option<String>,
}

impl Snapshot {
    fn identity(&self) -> Result<String> {
        let bytes = serde_json::to_vec(self).map_err(|e| Error::new("ownership", e))?;
        let digest = format!("{:x}", Sha256::digest(bytes));
        // Bind the dialog to the same path even if several roots contain this version.
        match &self.original {
            Some(dir) => {
                serde_json::to_string(&(digest, dir)).map_err(|e| Error::new("ownership", e))
            }
            None => Ok(digest),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Receipt {
    url: String,
    directory: (u64, u64),
    executable: Fingerprint,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bundled_config: Option<Fingerprint>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    resources: Option<String>,
}

fn bundled_config<P: Publisher>(dir: &Path) -> Result<Option<Fingerprint>> {
    let Some(name) = P::BUNDLED_CONFIG else {
        return Ok(None);
    };
    let path = dir.join(name);
    if !path.try_exists()? && !path.is_symlink() {
        return Ok(None);
    }
    Ok(Some(Fingerprint::read(&checked_private_file(&path, dir)?)?))
}

fn directory_id(dir: &Path) -> Result<(u64, u64)> {
    let meta = dir.symlink_metadata()?;
    if !meta.is_dir() || dir.canonicalize()? != dir {
        return Err(Error::new("ownership", dir.display()));
    }
    Ok((meta.dev(), meta.ino()))
}

fn snapshot<P: Publisher>(root: &Path, dir: &Path, version: &str) -> Result<Snapshot> {
    let directory = directory_id(dir)?;
    let receipt = checked_private_file(&dir.join(RECEIPT), dir)?;
    let before = Fingerprint::read(&receipt)?;
    let data: Receipt =
        serde_json::from_str(&import_config(&receipt)?).map_err(|e| Error::new("ownership", e))?;
    if data.url != P::url(version) || data.directory != directory {
        return Err(Error::new("ownership", "Installation receipt changed"));
    }
    let bin = dir.join(P::EXECUTABLE);
    if !bin.try_exists()? {
        return Err(Error::new("ownership", "Executable is missing"));
    }
    checked_private_file(&bin, dir)?;
    if Fingerprint::read(&bin)? != data.executable
        || bin.metadata()?.mode() & 0o111 == 0
        || Fingerprint::read(&receipt)? != before
    {
        return Err(Error::new("ownership", "Executable or receipt changed"));
    }
    Ok(Snapshot {
        root: directory_id(root)?,
        directory,
        receipt: Some(before),
        original: None,
        bin: data.executable,
        bundled_config: data.bundled_config,
        resources: data.resources,
    })
}

impl<P: Publisher> Packages<P> {
    pub fn owned_bin(packages: &Path, bin: &Path) -> bool {
        let Some(dir) = bin
            .ancestors()
            .nth(Path::new(P::EXECUTABLE).components().count())
        else {
            return false;
        };
        let Some(version) = dir
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|s| s.strip_prefix(P::BIN)?.strip_prefix('-'))
        else {
            return false;
        };
        dir.parent() == Some(packages)
            && P::valid(version)
            && bin == dir.join(P::EXECUTABLE)
            && snapshot::<P>(packages, dir, version).is_ok()
    }

    pub fn catalog(&self, owner: &ManagedDirectory) -> Result<Vec<ReleaseInfo>> {
        // Serialize cache fills. Selection and installation identity are refreshed
        // even on a disk cache hit and never inferred from a matching formula.
        let mut catalog = lock(&self.catalog)?;
        let cache = owner.create_subdirectory(Path::new("cache"))?;
        let versions = P::catalog(&cache)?;
        let root = owner.create_subdirectory(Path::new(P::DIRECTORY))?;
        let mut entries = BTreeMap::new();
        let mut rows = Vec::new();
        for version in versions {
            if !P::valid(&version) {
                return Err(Error::new("source", "Invalid release version"));
            }
            let dir = root.join(P::dirname(&version));
            let (state, removal_identity) = match snapshot::<P>(&root, &dir, &version) {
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
                url: P::url(&version),
                version: version.clone(),
                installed: state.is_some()
                    && P::INSTALL_MARKER.is_none_or(|name| {
                        checked_private_file(&dir.join(name), &dir)
                            .and_then(|path| Ok(path.metadata()?.mode() & 0o111 != 0))
                            .unwrap_or(false)
                    }),
                removal_identity,
                managed: state.is_some(),
            });
            entries.insert(version, state);
        }
        *catalog = entries;
        Ok(rows)
    }
    /// A provider with an independent transfer per release supplies its own
    /// catalog admission. Re-read the local identity even for offline removals.
    pub fn inspect_release(
        &self,
        owner: &ManagedDirectory,
        version: &str,
    ) -> Result<Option<String>> {
        if !P::valid(version) {
            return Err(Error::new("source", "Invalid release version"));
        }
        let mut catalog = lock(&self.catalog)?;
        let root = owner.create_subdirectory(Path::new(P::DIRECTORY))?;
        let dir = root.join(P::dirname(version));
        let state = if dir.try_exists()? {
            Some(snapshot::<P>(&root, &dir, version)?)
        } else {
            None
        };
        let identity = state.as_ref().map(Snapshot::identity).transpose()?;
        catalog.insert(version.to_owned(), state);
        Ok(identity)
    }

    pub fn install(&self, owner: &ManagedDirectory, version: &str) -> Result<Progress> {
        if !lock(&self.catalog)?.contains_key(version) {
            return Err(Error::new("catalog", "Choose a listed release"));
        }
        let packages = owner.create_subdirectory(Path::new(P::DIRECTORY))?;
        let cache = owner.create_subdirectory(Path::new("cache"))?;
        let destination = packages.join(P::dirname(version));
        if destination.is_symlink() {
            return Err(Error::new("ownership", destination.display()));
        }
        let roots = (directory_id(&packages)?, directory_id(&cache)?);
        let lease = owner.lease.clone();
        let release = version.to_owned();
        let revision = self.revision.clone();
        let publisher = self.publisher.clone();
        self.transfer
            .start(version, &destination.clone(), move |ctx| {
                let _lease = lease;
                let validate = || {
                    ctx.ensure_active()?;
                    if roots != (directory_id(&packages)?, directory_id(&cache)?)
                        || destination.is_symlink()
                    {
                        return Err(Error::new("ownership", "Installation destination changed"));
                    }
                    Ok(())
                };
                validate()?;
                install(ctx, &release, &cache, publisher.as_ref(), validate)?;
                revision.fetch_add(1, Ordering::Release);
                Ok(())
            })
    }

    /// The module holds the lifecycle lock until the final identity check and rename.
    /// A running service must call verify again immediately before stopping.
    pub fn remove(
        &self,
        owner: &ManagedDirectory,
        operation: &Mutex<()>,
        version: &str,
        identity: Option<&str>,
        before_remove: impl FnOnce(&Path, &dyn Fn() -> Result<()>) -> Result<()>,
    ) -> Result<Option<String>> {
        let mut catalog = lock(&self.catalog)?;
        let _op = lock(operation)?;
        let expected = catalog
            .get(version)
            .and_then(Option::as_ref)
            .ok_or_else(|| Error::new("ownership", "Select a managed version"))?;
        let changed = || Error::new("ownership", "Installation changed since confirmation");
        if let Some(token) = identity
            && token != expected.identity()?
        {
            return Err(changed());
        }
        let warning = self.transfer.while_idle(|| {
            let dir = expected
                .original
                .clone()
                .unwrap_or_else(|| owner.path.join(P::DIRECTORY).join(P::dirname(version)));
            let root = dir.parent().ok_or_else(changed)?;
            let check = |path: &Path| -> Result<()> {
                let current = if let Some(original) = &expected.original {
                    if identity.is_none() {
                        return Err(changed());
                    }
                    flyenv::snapshot_at::<P>(root, path, original, version)?
                } else {
                    snapshot::<P>(root, path, version)?
                };
                if current != *expected || bundled_config::<P>(path)? != expected.bundled_config {
                    return Err(changed());
                }
                P::check_removal(path)?;
                P::check_resources(path, expected.resources.as_deref())
            };
            let verify = || {
                check_active()?;
                check(&dir)
            };
            verify()?;
            before_remove(&dir, &verify)?;
            let trash = tempfile::Builder::new()
                .prefix(".uninstall-")
                .tempdir_in(root)?;
            verify()?;
            let moved = trash.path().join("package");
            fs::rename(&dir, &moved)?;
            // Never let TempDir drop delete a replacement raced into the source path.
            let recovery = trash.keep();
            self.revision.fetch_add(1, Ordering::Release);
            if check(&moved).is_err() {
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

pub fn cached_archive(ctx: &InstallContext, cache: &Path, archive: &Path) -> Result<Option<File>> {
    if !cache.try_exists()? && !cache.is_symlink() {
        return Ok(None);
    }
    let root = cache
        .parent()
        .ok_or_else(|| Error::new("ownership", cache.display()))?;
    checked_private_file(cache, root)?;
    let mut source = File::open(cache)?;
    let mut output = File::create_new(archive)?;
    let mut buffer = [0u8; 65536];
    loop {
        ctx.ensure_active()?;
        let count = source.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        output.write_all(&buffer[..count])?;
    }
    Ok(Some(source))
}

pub fn directory_entry_matches(path: &Path, file: &File) -> Result<bool> {
    let old = file.metadata()?;
    let new = path.symlink_metadata()?;
    Ok(old.ino() == new.ino() && old.dev() == new.dev())
}

fn fetch<P: Publisher>(ctx: &InstallContext, version: &str, archive: &Path) -> Result<()> {
    let rt = runtime()?;
    rt.block_on(ctx.cancellable(async {
        let http = client()?;
        let mut failure = None;
        for url in P::urls(version) {
            let result = async {
                let response = http
                    .get(url)
                    .send()
                    .await
                    .and_then(reqwest::Response::error_for_status)
                    .map_err(network)?;
                write_archive(response, archive, ctx).await
            }
            .await;
            match result {
                Ok(()) => return Ok(()),
                Err(error) if error.code == "network" => {
                    failure = Some(error);
                    if archive.try_exists()? {
                        fs::remove_file(archive)?;
                    }
                }
                Err(error) => return Err(error),
            }
        }
        Err(failure.unwrap_or_else(|| Error::new("source", "No release download URL")))
    }))
}

fn install<P: Publisher>(
    ctx: &InstallContext,
    version: &str,
    cache: &Path,
    publisher: &P,
    validate: impl Fn() -> Result<()>,
) -> Result<()> {
    install_with(ctx, version, cache, publisher, validate, |ctx, archive| {
        fetch::<P>(ctx, version, archive)
    })
}

fn install_with<P: Publisher>(
    ctx: &InstallContext,
    version: &str,
    cache: &Path,
    publisher: &P,
    validate: impl Fn() -> Result<()>,
    fetch: impl FnOnce(&InstallContext, &Path) -> Result<()>,
) -> Result<()> {
    let staging = ctx.staging()?;
    if let Some(marker) = P::STAGING_MARKER {
        File::create_new(staging.path().join(marker))?;
    }
    let (_, extension) = P::ARCHIVE;
    let archive = staging.path().join(format!("download.{extension}"));
    let cached = cache.join(if extension.is_empty() {
        format!("{}-{version}", P::BIN)
    } else {
        format!("{}-{version}.{extension}", P::BIN)
    });
    validate()?;
    let prepare = || -> Result<(tempfile::TempDir, PathBuf)> {
        ctx.installing()?;
        let tree = P::extract(ctx, &archive, &staging, version)?;
        let root = P::root(tree.path(), version);
        let bin = checked_private_file(&root.join(P::EXECUTABLE), &root)?;
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
        P::verify(ctx, &root, version)?;
        Ok((tree, root))
    };
    publisher.seed_cache(ctx, version, cache, &archive)?;
    let specialized = P::download_archive(ctx, version, cache, &archive);
    let mut hit = true;
    let (_tree, root) = if let Some(result) = specialized {
        let hash = result?;
        ctx.update(|p| p.sha256 = Some(hash))?;
        prepare()?
    } else {
        let mut prepared = None;
        if let Some(source) = cached_archive(ctx, &cached, &archive)? {
            match prepare() {
                Ok(cached) => {
                    hit = true;
                    prepared = Some(cached);
                }
                Err(error) => {
                    ctx.ensure_active()?;
                    validate()?;
                    fs::remove_file(&archive)?;
                    if directory_entry_matches(&cached, &source)? {
                        fs::remove_file(&cached)?;
                    }
                    if !publisher.retry_invalid_cache(version, &error) {
                        return Err(error);
                    }
                }
            }
        }
        if let Some(prepared) = prepared {
            prepared
        } else {
            hit = false;
            validate()?;
            fetch(ctx, &archive)?;
            prepare()?
        }
    };
    validate()?;
    let directory = directory_id(&root)?;
    let bin = checked_private_file(&root.join(P::EXECUTABLE), &root)?;
    let executable = Fingerprint::read(&bin)?;
    validate()?;
    let resources = match P::prepare(ctx, &bin, cache) {
        Ok(result) => result,
        Err(error) => {
            ctx.update(|p| p.warning = Some(error.message))?;
            None
        }
    };
    validate()?;
    if directory_id(&root)? != directory
        || Fingerprint::read(&checked_private_file(&bin, &root)?)? != executable
    {
        return Err(Error::new("ownership", "The staged installation changed"));
    }
    let receipt = Receipt {
        url: P::url(version),
        directory,
        executable,
        resources,
        bundled_config: bundled_config::<P>(&root)?,
    };
    let mut file = File::create_new(root.join(RECEIPT))?;
    serde_json::to_writer(&mut file, &receipt).map_err(|e| Error::new("receipt", e))?;
    file.sync_all()?;
    validate()?;
    if !hit && let Err(e) = fs::hard_link(&archive, &cached) {
        eprintln!("Could not retain archive cache: {e}");
    }
    ctx.publish(staging, &root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc, time::Duration};

    #[derive(Default)]
    struct Fixture;

    impl Publisher for Fixture {
        const BIN: &'static str = "fixture";

        fn url(_version: &str) -> String {
            "https://example.invalid/fixture".into()
        }
        fn catalog(_cache: &Path) -> Result<Vec<String>> {
            Ok(Vec::new())
        }
        fn valid(_version: &str) -> bool {
            true
        }
        fn extract(
            _ctx: &InstallContext,
            archive: &Path,
            staging: &tempfile::TempDir,
            _version: &str,
        ) -> Result<tempfile::TempDir> {
            let tree = tempfile::tempdir_in(staging.path())?;
            let package = tree.path().join("package");
            fs::create_dir(&package)?;
            fs::write(package.join(Self::EXECUTABLE), fs::read(archive)?)?;
            Ok(tree)
        }
        fn root(tree: &Path, _version: &str) -> PathBuf {
            tree.join("package")
        }
        fn verify(_ctx: &InstallContext, root: &Path, _version: &str) -> Result<()> {
            if fs::read(root.join(Self::EXECUTABLE))? == b"bad" {
                return Err(Error::new("archive", "invalid cache"));
            }
            Ok(())
        }
    }

    #[test]
    fn invalid_cache_is_replaced_after_install_check_fails() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let cache = root.join("cache");
        fs::create_dir(&cache)?;
        fs::write(cache.join("fixture-1.0.0.zip"), b"bad")?;
        let destination = root.join("packages/fixture-1.0.0");
        fs::create_dir_all(destination.parent().unwrap())?;
        let transfer = Arc::new(Transfer::default());
        let (sender, receiver) = mpsc::channel();
        let worker_cache = cache.clone();
        transfer.start("1.0.0", &destination, move |ctx| {
            let result = install_with::<Fixture>(
                ctx,
                "1.0.0",
                &worker_cache,
                &Fixture,
                || Ok(()),
                |_ctx, archive| {
                    fs::write(archive, b"good")?;
                    Ok(())
                },
            );
            sender
                .send(result.as_ref().map(|_| ()).map_err(|e| format!("{e:?}")))
                .unwrap();
            result
        })?;
        assert_eq!(receiver.recv().unwrap(), Ok(()));
        transfer.shutdown(Duration::from_secs(3))?;
        assert_eq!(fs::read(destination.join("fixture"))?, b"good");
        assert_eq!(fs::read(cache.join("fixture-1.0.0.zip"))?, b"good");
        Ok(())
    }
}
