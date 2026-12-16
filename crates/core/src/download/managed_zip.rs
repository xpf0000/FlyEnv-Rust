//! Identity checks and transfer lifecycle for module-owned macOS release archives.
//! A module supplies the allowed source, layout, executable checks and stop policy.
use super::{
    InstallContext, Progress, Transfer, client, http::write_archive, parse_sha256, runtime,
};
use crate::files::{checked_private_file, import_config};
use flyenv_module_api::download::ReleaseInfo;
use flyenv_platform::{command::check_active, version_cache::Fingerprint};
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack},
    lock,
    managed::ManagedDirectory,
};
use reqwest::{Client, Response};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256, Sha512};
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

/// A standalone executable has a detached signature instead of an archive digest.
/// The publisher checks both cached and newly downloaded bytes before publication.
pub struct SignedBinary {
    pub extension: &'static str,
    pub verify: fn(&InstallContext, &Path, &str, &str) -> Result<bool>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArchiveDigest {
    Sha256,
    Sha512,
}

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
    const ARCHIVE_DIGEST: ArchiveDigest = ArchiveDigest::Sha256;
    const SIGNED_BINARY: Option<SignedBinary> = None;
    /// A bundled sample may have become user configuration since installation.
    const BUNDLED_CONFIG: Option<&'static str> = None;
    const METADATA_SOURCE: &'static str = "SHA256SUMS";
    /// Publishers sharing one distribution between separate tools can own
    /// its cache and verification. Return the SHA-256 of the private staged
    /// copy. The ordinary extraction and installation checks still apply.
    fn download_archive(
        _ctx: &InstallContext,
        _version: &str,
        _cache: &Path,
        _archive: &Path,
    ) -> Option<Result<String>> {
        None
    }
    type Asset;
    fn url(version: &str) -> String;
    fn catalog(cache: &Path) -> Result<Vec<String>>;
    fn valid(version: &str) -> bool;
    /// Return the pinned asset and either its declared digest or the detached signature
    /// passed to SIGNED_BINARY.verify.
    fn verified_asset(
        &self,
        client: &Client,
        version: &str,
    ) -> impl Future<Output = Result<(Self::Asset, String)>>;
    fn asset(client: &Client, asset: Self::Asset) -> impl Future<Output = Result<Response>>;
    fn root(tree: &Path, version: &str) -> PathBuf;
    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()>;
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
    receipt: Fingerprint,
    bin: Fingerprint,
    #[serde(skip_serializing_if = "Option::is_none")]
    bundled_config: Option<Fingerprint>,
    #[serde(skip_serializing_if = "Option::is_none")]
    resources: Option<String>,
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
    if data.url != P::url(version)
        || data.directory != directory
        || parse_sha256(&format!("sha256:{}", data.sha256)).is_err()
    {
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
        receipt: before,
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
            let root = owner.path.join(P::DIRECTORY);
            let dir = root.join(P::dirname(version));
            let check = |path: &Path| -> Result<()> {
                if snapshot::<P>(&root, path, version)? != *expected
                    || bundled_config::<P>(path)? != expected.bundled_config
                {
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
                .tempdir_in(&root)?;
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

// Copy a cache hit into this worker's private staging directory while
// hashing it. Never extract the mutable cache file after validating it.
fn cached_archive<P: Publisher>(
    ctx: &InstallContext,
    cache: &Path,
    archive: &Path,
    version: &str,
    proof: &str,
    discard_invalid: bool,
) -> Result<Option<String>> {
    if !cache.try_exists()? && !cache.is_symlink() {
        return Ok(None);
    }
    let root = cache
        .parent()
        .ok_or_else(|| Error::new("ownership", cache.display()))?;
    checked_private_file(cache, root)?;
    let mut source = File::open(cache)?;
    let mut file = File::create_new(archive)?;
    let mut hash = Sha256::new();
    let mut wide = (P::ARCHIVE_DIGEST == ArchiveDigest::Sha512).then(Sha512::new);
    let mut buffer = [0u8; 65536];
    let mut total = 0;
    loop {
        ctx.ensure_active()?;
        let count = source.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        total += count as u64;
        if total > P::MAX_PACKAGE {
            break;
        }
        hash.update(&buffer[..count]);
        if let Some(wide) = &mut wide {
            wide.update(&buffer[..count]);
        }
        file.write_all(&buffer[..count])?;
    }
    let digest = format!("{:x}", hash.finalize());
    if total <= P::MAX_PACKAGE
        && match P::SIGNED_BINARY {
            Some(signed) => (signed.verify)(ctx, archive, version, proof)?,
            None => match wide {
                Some(wide) => format!("{:x}", wide.finalize()).eq_ignore_ascii_case(proof),
                None => digest == proof,
            },
        }
    {
        return Ok(Some(digest));
    }
    fs::remove_file(archive)?;
    if discard_invalid && directory_entry_matches(cache, &source)? {
        fs::remove_file(cache)?
    }
    Ok(None)
}

fn directory_entry_matches(path: &Path, file: &File) -> Result<bool> {
    let old = file.metadata()?;
    let new = path.symlink_metadata()?;
    Ok(old.ino() == new.ino() && old.dev() == new.dev())
}

// Standalone executable signatures are checked against the publisher key
// on every cache hit. A local digest alone can never authorize installation.
fn cached_signature(cache: &Path, name: &str) -> Option<String> {
    let file = checked_private_file(&cache.join(name), cache).ok()?;
    if file.metadata().ok()?.len() > 4096 {
        return None;
    }
    serde_json::from_str(&import_config(&file).ok()?).ok()
}

fn download<P: Publisher>(
    ctx: &InstallContext,
    version: &str,
    publisher: &P,
    cached: &Path,
    archive: &Path,
    signature: Option<&str>,
    validate: &impl Fn() -> Result<()>,
) -> Result<(String, String, bool)> {
    ctx.metadata_source(P::METADATA_SOURCE)?;
    if let Some(proof) = signature
        && let Some(hash) = cached_archive::<P>(ctx, cached, archive, version, proof, false)?
    {
        return Ok((proof.to_owned(), hash, true));
    }
    let http = client()?;
    let rt = runtime()?;
    let (id, proof) = rt.block_on(ctx.cancellable(publisher.verified_asset(&http, version)))?;
    validate()?;
    let mut expected = Vec::new();
    let mut sha512 = None;
    if P::SIGNED_BINARY.is_none() {
        match P::ARCHIVE_DIGEST {
            ArchiveDigest::Sha256 => {
                parse_sha256(&format!("sha256:{proof}"))?;
                expected.push(proof.as_str());
            }
            ArchiveDigest::Sha512 => {
                if proof.len() != 128 || !proof.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err(Error::new("checksum", "Malformed SHA-512 publisher digest"));
                }
                sha512 = Some(proof.as_str());
            }
        }
    }
    if let Some(hash) = cached_archive::<P>(ctx, cached, archive, version, &proof, true)? {
        return Ok((proof, hash, true));
    }
    let hash = rt.block_on(ctx.cancellable(async {
        let response = P::asset(&http, id).await?;
        write_archive(response, archive, P::MAX_PACKAGE, &expected, sha512, ctx).await
    }))?;
    Ok((proof, hash, false))
}

fn install<P: Publisher>(
    ctx: &InstallContext,
    version: &str,
    cache: &Path,
    publisher: &P,
    validate: impl Fn() -> Result<()>,
) -> Result<()> {
    let staging = ctx.staging()?;
    if let Some(marker) = P::STAGING_MARKER {
        File::create_new(staging.path().join(marker))?;
    }
    let (_, extension) = P::ARCHIVE;
    let extension = P::SIGNED_BINARY.map_or(extension, |signed| signed.extension);
    let archive = staging.path().join(format!("download.{extension}"));
    let cached = cache.join(format!("{}-{version}.{extension}", P::BIN));
    let signature_name = format!("{}-{version}.{extension}.sig", P::BIN);
    let saved = P::SIGNED_BINARY.and_then(|_| cached_signature(cache, &signature_name));
    validate()?;
    let (proof, hash, hit) =
        if let Some(result) = P::download_archive(ctx, version, cache, &archive) {
            let hash = result?;
            parse_sha256(&format!("sha256:{hash}"))?;
            (String::new(), hash, true)
        } else {
            download(
                ctx,
                version,
                publisher,
                &cached,
                &archive,
                saved.as_deref(),
                &validate,
            )?
        };
    if hit {
        ctx.update(|p| p.sha256 = Some(hash.clone()))?;
    }
    let tree = if let Some(signed) = P::SIGNED_BINARY {
        validate()?;
        // Install a separate inode. Editing a cached download must never
        // change the installed command or invalidate its receipt.
        let tree = tempfile::tempdir_in(staging.path())?;
        let command = tree.path().join(P::EXECUTABLE);
        fs::copy(&archive, &command)?;
        if !(signed.verify)(ctx, &command, version, &proof)? {
            return Err(Error::new("checksum", "Invalid publisher signature"));
        }
        ctx.installing()?;
        fs::set_permissions(&command, fs::Permissions::from_mode(0o700))?;
        tree
    } else {
        ctx.installing()?;
        P::extract(ctx, &archive, &staging, version)?
    };
    let root = P::root(tree.path(), version);
    validate()?;
    let directory = directory_id(&root)?;
    P::verify(ctx, &root, version)?;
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
        sha256: hash,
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
    if P::SIGNED_BINARY.is_some()
        && saved.as_ref() != Some(&proof)
        && !cache.join(&signature_name).is_symlink()
        && let Err(e) = flyenv_shared::preferences::write(cache, &signature_name, &proof)
    {
        eprintln!("Could not retain release signature: {e}");
    }
    ctx.publish(staging, &root)
}
