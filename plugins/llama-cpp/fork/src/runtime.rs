//! FlyEnv c39c72d plugins/llamacpp/fork/{runtime,LlamaCpp/index}.ts.
//! The calling module owns the target's mutation gate and lifetime lease.
//! Only the active transfer may publish a staged runtime.
mod archive;
mod github;
mod publish;
pub(crate) use publish::rename_exclusive;
#[cfg(test)]
mod tests;

use flyenv_core::{
    download::{InstallContext, request_io},
    files::{checked_private_file, import_config},
};
use flyenv_module_api::download::ReleaseInfo;
use flyenv_platform::version_cache::Fingerprint;
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Component, Path, PathBuf},
};

const LIMIT: u64 = 512 * 1024 * 1024;
const MANIFEST: &str = "flyenv-runtime.json";
const SUFFIX: &str = "-macos-arm64-metal";
const SERVER: &str = "llama-server";

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Channel {
    #[default]
    Stable,
    Prerelease,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Variant {
    release: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    promoted_as: Option<String>,
    asset_name: String,
    asset_url: String,
    size: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    sha256: Option<String>,
}

#[derive(Serialize)]
struct Record<'a> {
    #[serde(flatten)]
    variant: &'a Variant,
    platform: &'static str,
    arch: &'static str,
    backend: &'static str,
    executable: &'a Path,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    release: String,
    platform: String,
    arch: String,
    backend: String,
    executable: Option<PathBuf>,
    promoted_as: Option<String>,
    cuda_version: Option<String>,
    companion: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Runtime {
    pub release: String,
    pub promoted_as: Option<String>,
    pub bin: PathBuf,
    pub path: PathBuf,
    pub backend: String,
    pub note: String,
    pub identity: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CatalogRow {
    #[serde(flatten)]
    pub release: ReleaseInfo,
    pub size: u64,
    pub promoted_as: Option<String>,
}

fn invalid() -> Error {
    Error::new("ownership", "Invalid or changed llama.cpp runtime")
}

fn valid(tag: &str) -> bool {
    (1..=120).contains(&tag.len())
        && tag.as_bytes()[0].is_ascii_alphanumeric()
        && tag
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
}

pub(crate) fn target(root: &Path, release: &str) -> Result<PathBuf> {
    if !valid(release) {
        return Err(Error::new("version", "Invalid llama.cpp release"));
    }
    Ok(root.join("runtimes").join(format!("{release}{SUFFIX}")))
}

fn directory(path: &Path) -> Result<(u64, u64)> {
    let m = path.symlink_metadata()?;
    if !m.is_dir() || path.canonicalize()? != path {
        return Err(invalid());
    }
    Ok((m.dev(), m.ino()))
}

fn subdirectory(root: &Path, name: &str) -> Result<PathBuf> {
    directory(root)?;
    let path = root.join(name);
    if let Err(error) = fs::create_dir(&path)
        && error.kind() != std::io::ErrorKind::AlreadyExists
    {
        return Err(error.into());
    }
    directory(&path)?;
    Ok(path)
}

fn read_runtime(path: &Path, release: &str) -> Result<Runtime> {
    let dir = directory(path)?;
    let file = checked_private_file(&path.join(MANIFEST), path)?;
    let initial = Fingerprint::read(&file)?;
    let doc: Manifest =
        serde_json::from_str(&import_config(&file)?).map_err(|e| Error::new("manifest", e))?;
    if !valid(release)
        || doc.release != release
        || doc.platform != "macos"
        || doc.arch != "arm64"
        || doc.backend != "metal"
        || doc.companion.is_some()
        || doc.cuda_version.is_some()
    {
        return Err(invalid());
    }
    let relative = doc
        .executable
        .as_deref()
        .unwrap_or_else(|| Path::new(SERVER));
    if !relative
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case(std::ffi::OsStr::new(SERVER)))
        || !relative
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
    {
        return Err(invalid());
    }
    let bin = checked_private_file(&path.join(relative), path)?;
    if bin.metadata()?.permissions().mode() & 0o111 == 0
        || initial != Fingerprint::read(&file)?
        || directory(path)? != dir
    {
        return Err(invalid());
    }
    let bytes = serde_json::to_vec(&(release, dir, initial, Fingerprint::read(&bin)?))
        .map_err(|e| Error::new("manifest", e))?;
    Ok(Runtime {
        release: release.into(),
        promoted_as: doc.promoted_as.filter(|tag| valid(tag)),
        bin,
        path: path.into(),
        backend: doc.backend,
        note: r#"{"platform":"macos","arch":"arm64","backend":"metal"}"#.into(),
        identity: format!("{:x}", Sha256::digest(bytes)),
    })
}

pub(crate) fn verify(root: &Path, bin: &Path) -> Result<Runtime> {
    let base = root.join("runtimes");
    let release = bin
        .strip_prefix(&base)
        .ok()
        .and_then(|p| p.iter().next())
        .and_then(|s| s.to_str())
        .and_then(|s| s.strip_suffix(SUFFIX))
        .ok_or_else(invalid)?;
    let row = read_runtime(&target(root, release)?, release)?;
    if row.bin != bin {
        return Err(invalid());
    }
    Ok(row)
}

pub(crate) fn scan(root: &Path) -> Result<Vec<Runtime>> {
    let base = root.join("runtimes");
    if !base.is_symlink() && !base.try_exists()? {
        return Ok(Vec::new());
    }
    let before = directory(&base)?;
    let mut installed = Vec::new();
    for entry in fs::read_dir(&base)? {
        flyenv_platform::command::check_active()?;
        let entry = entry?;
        let name = entry.file_name();
        let Some(tag) = name
            .to_str()
            .and_then(|s| s.strip_suffix(SUFFIX))
            .filter(|s| valid(s))
        else {
            continue;
        };
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let manifest = entry.path().join(MANIFEST);
        if !manifest.is_symlink() && !manifest.try_exists()? {
            continue;
        }
        installed.push(read_runtime(&entry.path(), tag)?);
    }
    if directory(&base)? != before {
        return Err(invalid());
    }
    installed.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(installed)
}

fn merge(pins: &[Variant], installed: Vec<Runtime>) -> Vec<CatalogRow> {
    let mut local: BTreeMap<_, _> = installed
        .into_iter()
        .map(|row| (row.release.clone(), row))
        .collect();
    let mut rows = Vec::new();
    for pin in pins {
        let installed = local.remove(&pin.release);
        let promoted_as = pin
            .promoted_as
            .clone()
            .or_else(|| installed.as_ref()?.promoted_as.clone());
        let identity = installed.map(|row| row.identity);
        rows.push(CatalogRow {
            release: ReleaseInfo {
                version: pin.release.clone(),
                url: pin.asset_url.clone(),
                installed: identity.is_some(),
                managed: identity.is_some(),
                removal_identity: identity,
            },
            size: pin.size,
            promoted_as,
        });
    }
    for (version, row) in local {
        rows.push(CatalogRow {
            release: ReleaseInfo {
                version,
                url: row.path.to_string_lossy().into_owned(),
                installed: true,
                managed: true,
                removal_identity: Some(row.identity),
            },
            size: 0,
            promoted_as: row.promoted_as,
        });
    }
    rows
}

#[derive(Serialize)]
pub(crate) struct Catalog {
    pub rows: Vec<CatalogRow>,
    pub warning: Option<String>,
}

fn merge_catalog(pins: Result<github::Rows>, local: Vec<Runtime>) -> Result<Catalog> {
    match pins {
        Ok(pins) => Ok(Catalog {
            rows: merge(&pins, local),
            warning: None,
        }),
        Err(error) if matches!(error.code, "closing" | "cancelled") => Err(error),
        Err(error) => Ok(Catalog {
            rows: merge(&[], local),
            warning: Some(error.message),
        }),
    }
}

pub(crate) fn catalog_rows(root: &Path, channel: Channel, refresh: bool) -> Result<Catalog> {
    flyenv_platform::command::check_active()?;
    let before = directory(root)?;
    let pins = request_io(github::releases(channel, refresh));
    flyenv_platform::command::check_active()?;
    if directory(root)? != before {
        return Err(invalid());
    }
    merge_catalog(pins, scan(root)?)
}
pub(crate) fn catalog(root: &Path, channel: Channel, refresh: bool) -> Result<Vec<ReleaseInfo>> {
    let result = catalog_rows(root, channel, refresh)?;
    if let Some(warning) = result.warning
        && result.rows.is_empty()
    {
        return Err(Error::new("catalog", warning));
    }
    Ok(result.rows.into_iter().map(|row| row.release).collect())
}

pub(crate) fn install(
    root: &Path,
    release: &str,
    channel: Channel,
    ctx: &InstallContext,
) -> Result<()> {
    let dest = target(root, release)?;
    if dest != ctx.destination() {
        return Err(invalid());
    }
    let base = subdirectory(root, "runtimes")?;
    let cache = subdirectory(root, "cache")?;
    let staging = subdirectory(root, "staging")?;
    let stage = tempfile::Builder::new()
        .prefix("llama-")
        .tempdir_in(&staging)?;
    let identities = || {
        Ok::<_, Error>((
            directory(root)?,
            directory(&base)?,
            directory(&cache)?,
            directory(&staging)?,
            directory(stage.path())?,
        ))
    };
    let before = identities()?;
    let check = || {
        ctx.ensure_active()?;
        if identities()? != before {
            return Err(invalid());
        }
        Ok(())
    };
    let previous = publish::snapshot(&dest, release)?;
    let rt = flyenv_core::download::runtime()?;
    let pins = rt.block_on(ctx.cancellable(github::releases(channel, false)))?;
    let pin = pins
        .iter()
        .find(|item| item.release == release)
        .ok_or_else(|| {
            Error::new(
                "source",
                "No official Metal archive for the selected llama.cpp release",
            )
        })?;
    check()?;
    let package = stage.path().join(&pin.asset_name);
    rt.block_on(ctx.cancellable(archive::download(pin, &package, &cache, ctx)))?;
    check()?;
    ctx.installing()?;
    let tree = archive::extract(&package, &stage, || ctx.ensure_active())?;
    let relative = publish::server(tree.path())?;
    let bin = tree.path().join(&relative);
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
    let fp = Fingerprint::read(&bin)?;
    check()?;
    publish::probe(&bin, stage.path(), || ctx.ensure_active())?;
    if Fingerprint::read(&bin)? != fp {
        return Err(invalid());
    }
    let record = Record {
        variant: pin,
        platform: "macos",
        arch: "arm64",
        backend: "metal",
        executable: &relative,
    };
    let mut output = fs::File::create_new(tree.path().join(MANIFEST))?;
    output
        .write_all(&serde_json::to_vec_pretty(&record).map_err(|e| Error::new("manifest", e))?)?;
    output.sync_all()?;
    drop(output);
    let staged = read_runtime(tree.path(), release)?.identity;
    ctx.commit(|| {
        check()?;
        publish::activate(tree.path(), &dest, release, &staged, previous.as_deref())
    })
}

pub(crate) fn check_removal(root: &Path, release: &str, identity: &str) -> Result<PathBuf> {
    flyenv_platform::command::check_active()?;
    let path = target(root, release)?;
    if read_runtime(&path, release)?.identity != identity {
        return Err(invalid());
    }
    Ok(path)
}

pub(crate) fn remove(root: &Path, release: &str, identity: &str) -> Result<()> {
    flyenv_platform::command::check_active()?;
    let path = target(root, release)?;
    directory(&root.join("runtimes"))?;
    publish::remove(&path, release, identity)
}
