//! Transfer lifecycle for module-owned release archives.
//! A module supplies the release URL, archive layout and stop policy.
mod catalog;
mod flyenv;
mod rows;
use super::{InstallContext, Progress, Transfer, client, http::write_archive, network, runtime};
use crate::{files::import_config, service_files::checked_private_file};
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
#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

pub trait Publisher: Default + Send + Sync + 'static {
    const BIN: &'static str;
    /// The original Static installer reports 100% before trying a cached
    /// archive. Other providers, including Node's default source, do not.
    const CACHED_ARCHIVE_PROGRESS: bool = false;
    /// A service row can offer local removal before the online feed was opened.
    /// This grants no installation rights and never admits an extra release URL.
    const INSTALLED_ROW_REMOVAL: bool = false;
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
    const EXPANDED_LIMIT: Option<u64> = None;
    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        _version: &str,
    ) -> Result<tempfile::TempDir> {
        if let Some(limit) = Self::EXPANDED_LIMIT {
            return flyenv_shared::archive::unpack_cancellable(
                archive,
                staging,
                Self::ARCHIVE.0,
                limit,
                || ctx.ensure_active(),
            );
        }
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
    fn sources(cache: &Path) -> Result<Vec<(String, String)>> {
        Ok(Self::catalog(cache)?
            .into_iter()
            .map(|v| {
                let url = Self::url(&v);
                (v, url)
            })
            .collect())
    }
    fn accepts_url(version: &str, url: &str) -> bool {
        url == Self::url(version)
    }
    /// Opt in to a module's previously published private receipt format.
    /// Both the executable and receipt are still pinned during confirmation.
    fn accepts_legacy_receipt(_version: &str, _text: &str) -> bool {
        false
    }
    fn extract_source(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        version: &str,
        _url: &str,
    ) -> Result<tempfile::TempDir> {
        Self::extract(ctx, archive, staging, version)
    }
    fn valid(version: &str) -> bool;
    /// Opt in to publishing under the original desktop AppDir and server/cache.
    /// Explicit test profiles still use the lease's private package directory.
    fn desktop_layout(_version: &str) -> Option<(PathBuf, String)> {
        None
    }
    /// Only publishers with a verified layout on each supported platform opt in.
    const NATIVE_DESKTOP_LAYOUT: bool = false;
    fn desktop_paths(profile: &Path) -> Result<Option<flyenv_platform::paths::ServerPaths>> {
        use flyenv_platform::paths::ServerPaths;
        if Self::NATIVE_DESKTOP_LAYOUT {
            return Ok(ServerPaths::for_service_profile(profile)?);
        }
        Ok(ServerPaths::for_profile(profile)?.cloned())
    }
    /// Nested helper packages can share their parent module's desktop profile
    /// without sharing its package lease, cache, or set of admitted versions.
    fn desktop_profile(module: &Path) -> Option<&Path> {
        module.parent()
    }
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

/// Opt-in policy for one owned server per module. Call inside Packages::remove
/// with the service operation lock held. Never stop an unrelated running row.
pub fn stop_owned_service(
    directory: &Path,
    identity: Option<&str>,
    active: flyenv_module_api::service::ServiceStatus,
    verify: &dyn Fn() -> Result<()>,
    stop: impl FnOnce() -> Result<()>,
) -> Result<()> {
    use flyenv_module_api::service::Phase;
    if matches!(
        active.state,
        Phase::Starting | Phase::Running | Phase::Stopping
    ) && active
        .bin
        .as_ref()
        .is_some_and(|bin| bin.starts_with(directory))
    {
        if active.state != Phase::Running || identity.is_none() {
            return Err(Error::new(
                "running",
                "Stop this service before removing its installation",
            ));
        }
        verify()?;
        stop()?;
    }
    Ok(())
}

pub const RECEIPT: &str = ".flyenv-install.json";

#[derive(Default)]
pub struct Packages<P: Publisher> {
    pub revision: Arc<AtomicU64>,
    pub transfer: Arc<Transfer>,
    rows: Option<Mutex<rows::Rows>>,
    feed: Mutex<()>,
    catalog: Mutex<BTreeMap<String, Selection>>,
    publisher: Arc<P>,
}

// Admission and the chosen upstream are one snapshot. Refreshing during
// a transfer may change the next URL, never the one used by the running worker.
struct Selection {
    url: String,
    state: Option<Snapshot>,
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
    #[cfg(unix)]
    return Ok((meta.dev(), meta.ino()));
    #[cfg(windows)]
    {
        flyenv_platform::paths::check_profile(dir)?;
        Ok(flyenv_platform::windows_private::directory_index(dir)?)
    }
}

fn is_executable(path: &Path) -> Result<bool> {
    #[cfg(unix)]
    return Ok(path.metadata()?.mode() & 0o111 != 0);
    #[cfg(windows)]
    {
        flyenv_platform::windows_private::file_index(path)?;
        Ok(path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("exe")))
    }
}

fn snapshot<P: Publisher>(root: &Path, dir: &Path, version: &str) -> Result<Snapshot> {
    let directory = directory_id(dir)?;
    let receipt = checked_private_file(&dir.join(RECEIPT), dir)?;
    let before = Fingerprint::read(&receipt)?;
    let text = import_config(&receipt)?;
    let data: Receipt = match serde_json::from_str(&text) {
        Ok(data) => data,
        Err(_) if P::accepts_legacy_receipt(version, &text) => Receipt {
            url: P::url(version),
            directory,
            executable: Fingerprint::read(&checked_private_file(&dir.join(P::EXECUTABLE), dir)?)?,
            bundled_config: None,
            resources: None,
        },
        Err(error) => return Err(Error::new("ownership", error)),
    };
    if !P::accepts_url(version, &data.url) || data.directory != directory {
        return Err(Error::new("ownership", "Installation receipt changed"));
    }
    let bin = dir.join(P::EXECUTABLE);
    if !bin.try_exists()? {
        return Err(Error::new("ownership", "Executable is missing"));
    }
    checked_private_file(&bin, dir)?;
    if Fingerprint::read(&bin)? != data.executable
        || !is_executable(&bin)?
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

fn record_state<P: Publisher>(
    catalog: &mut BTreeMap<String, Selection>,
    version: &str,
    state: Option<Snapshot>,
) {
    catalog
        .entry(version.to_owned())
        .or_insert_with(|| Selection {
            url: P::url(version),
            state: None,
        })
        .state = state;
}

impl<P: Publisher> Packages<P> {
    /// Check the current module-owned selection without issuing a second catalog request.
    pub fn listed(&self, version: &str) -> Result<bool> {
        Ok(lock(&self.catalog)?.contains_key(version))
    }

    fn installed_snapshot(owner: &ManagedDirectory, version: &str) -> Result<Option<Snapshot>> {
        if !P::valid(version) {
            return Ok(None);
        }
        let root = owner.path.join(P::DIRECTORY);
        let dir = root.join(P::dirname(version));
        if dir.is_symlink() || dir.try_exists()? {
            return snapshot::<P>(&root, &dir, version).map(Some);
        }
        if let Some(paths) = flyenv::layout::<P>(owner, version)?
            && paths.directory.try_exists()?
        {
            return paths.snapshot::<P>(version).map(Some);
        }
        Ok(None)
    }

    /// Prompt verification is read-only and independent of feed availability.
    /// An absent or replaced tree cannot become a new selection here.
    pub fn removal_identity(
        &self,
        owner: &ManagedDirectory,
        version: &str,
    ) -> Result<Option<String>> {
        let catalog = lock(&self.catalog)?;
        if P::INSTALLED_ROW_REMOVAL {
            return Self::installed_snapshot(owner, version)?
                .as_ref()
                .map(Snapshot::identity)
                .transpose();
        }
        let Some(expected) = catalog.get(version).and_then(|entry| entry.state.as_ref()) else {
            return Ok(None);
        };
        let current = if let Some(original) = &expected.original {
            let Some(root) = original.parent() else {
                return Ok(None);
            };
            flyenv::snapshot_at::<P>(root, original, original, version)
        } else {
            let root = owner.path.join(P::DIRECTORY);
            snapshot::<P>(&root, &root.join(P::dirname(version)), version)
        };
        match current {
            Ok(row) if row == *expected => Ok(Some(row.identity()?)),
            _ => Ok(None),
        }
    }

    /// Re-verify a published receipt at a module-selected path. Does not
    /// admit a release, grant deletion rights, or accept a missing receipt.
    pub fn verify_receipt(directory: &Path, version: &str) -> Result<()> {
        let root = directory
            .parent()
            .filter(|_| P::valid(version))
            .ok_or_else(|| Error::new("ownership", directory.display()))?;
        snapshot::<P>(root, directory, version).map(drop)
    }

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

    pub fn install(&self, owner: &ManagedDirectory, version: &str) -> Result<Progress> {
        let url = lock(&self.catalog)?
            .get(version)
            .map(|entry| entry.url.clone())
            .ok_or_else(|| Error::new("catalog", "Choose a listed release"))?;
        let (destination, cache, cached_name) =
            if let Some(paths) = flyenv::layout::<P>(owner, version)? {
                paths.prepare(owner)?;
                (paths.directory, paths.cache, Some(paths.archive))
            } else {
                let packages = owner.create_subdirectory(Path::new(P::DIRECTORY))?;
                let cache = owner.create_subdirectory(Path::new("cache"))?;
                (packages.join(P::dirname(version)), cache, None)
            };
        let packages = destination
            .parent()
            .ok_or_else(|| Error::new("path", destination.display()))?
            .to_owned();
        if destination.is_symlink() {
            return Err(Error::new("ownership", destination.display()));
        }
        let roots = (directory_id(&packages)?, directory_id(&cache)?);
        let lease = owner.lease.clone();
        let release = version.to_owned();
        let revision = Arc::clone(&self.revision);
        let publisher = Arc::clone(&self.publisher);
        self.start_transfer(version, &destination, move |ctx| {
            let _lease = lease;
            let validate = || {
                ctx.ensure_active()?;
                if roots != (directory_id(&packages)?, directory_id(&cache)?)
                    || ctx.destination().is_symlink()
                {
                    return Err(Error::new("ownership", "Installation destination changed"));
                }
                Ok(())
            };
            validate()?;
            let archive = cache.join(cached_name.unwrap_or_else(|| archive_name::<P>(&release)));
            install(ctx, &release, &url, &archive, publisher.as_ref(), validate)?;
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
        // Inline removal binds the exact offline selection to its submitted
        // token. A legacy request without a token still requires a catalog row.
        let selected;
        let expected = if P::INSTALLED_ROW_REMOVAL && identity.is_some() {
            selected = Self::installed_snapshot(owner, version)?;
            selected.as_ref()
        } else {
            catalog.get(version).and_then(|entry| entry.state.as_ref())
        }
        .ok_or_else(|| Error::new("ownership", "Select a managed version"))?;
        let changed = || Error::new("ownership", "Installation changed since confirmation");
        if let Some(token) = identity
            && token != expected.identity()?
        {
            return Err(changed());
        }
        let warning = self.for_removal(version)?.while_idle(|| {
            let managed;
            let dir = match &expected.original {
                Some(original) => original,
                None => {
                    managed = owner.path.join(P::DIRECTORY).join(P::dirname(version));
                    &managed
                }
            };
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
                check(dir)
            };
            verify()?;
            before_remove(dir, &verify)?;
            let trash = tempfile::Builder::new()
                .prefix(".uninstall-")
                .tempdir_in(root)?;
            verify()?;
            let moved = trash.path().join("package");
            fs::rename(dir, &moved)?;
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
        if let Some(entry) = catalog.get_mut(version) {
            entry.state = None;
        }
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
    #[cfg(unix)]
    {
        let old = file.metadata()?;
        let new = path.symlink_metadata()?;
        Ok(old.ino() == new.ino() && old.dev() == new.dev())
    }
    #[cfg(windows)]
    {
        let id = flyenv_platform::windows_private::file_identity(file)?;
        Ok(id == crate::files::windows::selected_id(path)?)
    }
}

fn fetch(ctx: &InstallContext, urls: Vec<String>, archive: &Path) -> Result<()> {
    let rt = runtime()?;
    rt.block_on(ctx.cancellable(async {
        let http = client()?;
        let mut failure = None;
        for url in urls {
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

fn archive_name<P: Publisher>(version: &str) -> String {
    let extension = P::ARCHIVE.1;
    if extension.is_empty() {
        format!("{}-{version}", P::BIN)
    } else {
        format!("{}-{version}.{extension}", P::BIN)
    }
}

fn install<P: Publisher>(
    ctx: &InstallContext,
    version: &str,
    url: &str,
    cached: &Path,
    publisher: &P,
    validate: impl Fn() -> Result<()>,
) -> Result<()> {
    install_file(
        ctx,
        version,
        url,
        cached,
        publisher,
        validate,
        |ctx, archive| {
            let urls = if url == P::url(version) {
                P::urls(version)
            } else {
                vec![url.to_owned()]
            };
            fetch(ctx, urls, archive)
        },
    )
}

#[cfg(test)]
fn install_with<P: Publisher>(
    ctx: &InstallContext,
    version: &str,
    url: &str,
    cache: &Path,
    publisher: &P,
    validate: impl Fn() -> Result<()>,
    fetch: impl FnOnce(&InstallContext, &Path) -> Result<()>,
) -> Result<()> {
    install_file(
        ctx,
        version,
        url,
        &cache.join(archive_name::<P>(version)),
        publisher,
        validate,
        fetch,
    )
}

fn install_file<P: Publisher>(
    ctx: &InstallContext,
    version: &str,
    url: &str,
    cached: &Path,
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
    let cache = cached
        .parent()
        .ok_or_else(|| Error::new("path", cached.display()))?;
    validate()?;
    let prepare = || -> Result<(tempfile::TempDir, PathBuf)> {
        ctx.installing()?;
        let tree = P::extract_source(ctx, &archive, &staging, version, url)?;
        let root = P::root(tree.path(), version);
        let bin = checked_private_file(&root.join(P::EXECUTABLE), &root)?;
        #[cfg(unix)]
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
        #[cfg(windows)]
        if !is_executable(&bin)? {
            return Err(Error::new("archive", "Expected a Windows application"));
        }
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
        if let Some(source) = cached_archive(ctx, cached, &archive)? {
            let result = if P::CACHED_ARCHIVE_PROGRESS {
                ctx.extract_cached(prepare)
            } else {
                prepare()
            };
            match result {
                Ok(cached) => {
                    hit = true;
                    prepared = Some(cached);
                }
                Err(error) => {
                    ctx.ensure_active()?;
                    validate()?;
                    fs::remove_file(&archive)?;
                    if directory_entry_matches(cached, &source)? {
                        fs::remove_file(cached)?;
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
        url: url.to_owned(),
        directory,
        executable,
        resources,
        bundled_config: bundled_config::<P>(&root)?,
    };
    let mut file = File::create_new(root.join(RECEIPT))?;
    serde_json::to_writer(&mut file, &receipt).map_err(|e| Error::new("receipt", e))?;
    file.sync_all()?;
    validate()?;
    if !hit && let Err(e) = fs::hard_link(&archive, cached) {
        eprintln!("Could not retain archive cache: {e}");
    }
    ctx.publish(staging, &root)
}

#[cfg(all(unix, test))]
mod tests;
