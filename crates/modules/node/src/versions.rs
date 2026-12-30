//! Node's managed releases use the common receipt, private staging, cache
//! and atomic publication policy, with a separate transfer per version.
mod dist;

use super::{
    NodeModule,
    local::{Installed, Local},
};
use dist::{Node, parts};
use flyenv_core::{
    command_env,
    download::{
        Progress, TransferState,
        managed_zip::{Packages as Release, Publisher},
    },
};
use flyenv_module_api::{
    download::ReleaseInfo,
    module::{ModuleOperation, VersionProvider},
};
use flyenv_platform::paths::ServerPaths;
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory, preferences};
use serde::{Deserialize, Serialize};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

#[derive(Default)]
struct Transfers {
    entries: BTreeMap<String, Arc<Release<Node>>>,
    last: Option<Arc<Release<Node>>>,
}
pub(super) struct Packages {
    owner: ManagedDirectory,
    catalog: Mutex<Vec<String>>,
    transfers: Mutex<Transfers>,
    removal: Mutex<()>,
    pub(super) revision: Arc<std::sync::atomic::AtomicU64>,
    pub(super) sessions: Mutex<BTreeMap<u64, PathBuf>>,
}

fn existing(root: &Path) -> Result<Vec<(String, PathBuf)>> {
    if !root.try_exists()? {
        return Ok(vec![]);
    }
    let mut versions = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(v) = name
            .to_str()
            .and_then(|s| s.strip_prefix('v'))
            .filter(|s| parts(s).is_some())
        else {
            continue;
        };
        let bin = entry.path().join(Node::EXECUTABLE);
        if bin
            .metadata()
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
            && bin.canonicalize().is_ok_and(|p| p == bin)
        {
            versions.push((v.to_owned(), bin));
        }
    }
    Ok(versions)
}

impl Packages {
    pub(super) fn new(owner: &ManagedDirectory) -> Result<Self> {
        let root = owner.create_subdirectory(Path::new(Node::DIRECTORY))?;
        // The module lease excludes live workers. Keep unmarked directories,
        // symlinks and quarantine files left for manual recovery.
        for entry in fs::read_dir(&root)? {
            let entry = entry?;
            if entry.file_type()?.is_dir()
                && entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".transfer-")
                && let Some(marker) = Node::STAGING_MARKER
                && flyenv_core::files::checked_private_file(
                    &entry.path().join(marker),
                    &entry.path(),
                )
                .is_ok()
                && let Err(error) = fs::remove_dir_all(entry.path())
            {
                eprintln!("Node transfer cleanup: {error}");
            }
        }
        Ok(Self {
            owner: ManagedDirectory {
                path: owner.path.clone(),
                lease: owner.lease.clone(),
            },
            catalog: Default::default(),
            transfers: Default::default(),
            removal: Default::default(),
            sessions: Default::default(),
            revision: Default::default(),
        })
    }
    fn root(&self) -> Result<PathBuf> {
        self.owner.create_subdirectory(Path::new(Node::DIRECTORY))
    }
    pub(super) fn binaries(&self) -> Result<BTreeSet<PathBuf>> {
        Ok(existing(&self.root()?)?
            .into_iter()
            .map(|(_, p)| p)
            .collect())
    }
    fn release(&self, v: &str) -> Result<Arc<Release<Node>>> {
        if parts(v).is_none() {
            return Err(Error::new("version", "Unsupported Node release"));
        }
        Ok(lock(&self.transfers)?
            .entries
            .entry(v.into())
            .or_insert_with(|| {
                let mut release = Release::default();
                release.revision = self.revision.clone();
                Arc::new(release)
            })
            .clone())
    }
    fn local(&self) -> Result<Installed> {
        let root = self.root()?;
        let mut rows = BTreeMap::new();
        for (version, bin) in existing(&root)? {
            let removal_identity = self
                .release(&version)
                .and_then(|r| r.inspect_release(&self.owner, &version))
                .unwrap_or_default();
            rows.insert(
                version.clone(),
                Local {
                    version,
                    bin,
                    removal_identity,
                },
            );
        }
        let mut warnings = Vec::new();
        let mut legacy_current = None;
        let mut legacy_binding = false;
        let shared = ServerPaths::for_profile(
            self.owner
                .path
                .parent()
                .ok_or_else(|| Error::new("path", "Missing profile"))?,
        )?;
        // Service discovery and the FlyEnv tab read the same RunPath. Only
        // the account's normal profile can obtain a shared removal identity.
        let fallback;
        let selected = match shared {
            Some(paths) => Some(&paths.run),
            None => {
                fallback = ServerPaths::current()
                    .ok()
                    .and_then(|paths| paths.run.canonicalize().ok());
                fallback.as_ref()
            }
        };
        if let Some(legacy) = selected {
            let link = legacy.join("env/node");
            if link.is_symlink() || link.exists() {
                legacy_binding = true;
                legacy_current = ["node", "bin/node"]
                    .iter()
                    .map(|p| link.join(p))
                    .find(|p| p.is_file())
                    .and_then(|p| p.canonicalize().ok());
            }
            let source = legacy.join("app/nodejs");
            let versions = existing(&source).unwrap_or_else(|error| {
                warnings.push(format!("{} · {error}", source.display()));
                Vec::new()
            });
            for (version, bin) in versions {
                if rows.contains_key(&version) {
                    continue;
                }
                let removal_identity = if shared.is_some() {
                    self.release(&version)
                        .and_then(|release| release.inspect_installation(&self.owner, &version))
                        .unwrap_or_default()
                } else {
                    None
                };
                rows.insert(
                    version.clone(),
                    Local {
                        version,
                        bin,
                        removal_identity,
                    },
                );
            }
        }
        let mut versions: Vec<_> = rows.into_values().collect();
        versions.sort_by_cached_key(|v| Reverse(parts(&v.version)));
        Ok(Installed {
            root,
            versions,
            legacy_current,
            legacy_binding,
            warnings,
            arm: cfg!(target_arch = "aarch64"),
        })
    }
    pub(super) fn shutdown(&self) -> Result<()> {
        let entries = lock(&self.transfers)?;
        let deadline = Instant::now() + Duration::from_secs(5);
        for r in entries.entries.values() {
            r.transfer.cancel()?;
        }
        let mut result = Ok(());
        for r in entries.entries.values() {
            result = result.and(
                r.transfer
                    .shutdown(deadline.saturating_duration_since(Instant::now())),
            );
        }
        result
    }
}

impl VersionProvider for NodeModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        let packages = &self.packages;
        let versions = {
            let mut entries = lock(&packages.catalog)?;
            if entries.is_empty() {
                let cache = packages.owner.create_subdirectory(Path::new("cache"))?;
                *entries = Node::catalog(&cache)?;
            }
            entries.clone()
        };
        let mut local: BTreeMap<_, _> = packages
            .local()?
            .versions
            .into_iter()
            .map(|row| (row.version, row.removal_identity))
            .collect();
        Ok(versions
            .into_iter()
            .map(|version| {
                let receipt = local.remove(&version);
                ReleaseInfo {
                    url: Node::url(&version),
                    version,
                    installed: receipt.is_some(),
                    managed: receipt.as_ref().is_some_and(Option::is_some),
                    removal_identity: receipt.flatten(),
                }
            })
            .collect())
    }
    fn install(&self, version: &str) -> Result<Progress> {
        let packages = &self.packages;
        if !Node::valid(version) || !lock(&packages.catalog)?.iter().any(|v| v == version) {
            return Err(Error::new("catalog", "Select a listed Node release"));
        }
        let release = packages.release(version)?;
        if packages
            .local()?
            .versions
            .iter()
            .any(|r| r.version == version)
        {
            return Err(Error::new("installed", "This release is already installed"));
        }
        release.inspect_release(&packages.owner, version)?;
        let mut jobs = lock(&packages.transfers)?;
        let progress = release.install(&packages.owner, version)?;
        jobs.last = Some(release);
        Ok(progress)
    }
    fn progress(&self) -> Result<Progress> {
        lock(&self.packages.transfers)?
            .last
            .as_ref()
            .map_or_else(|| Ok(Progress::default()), |r| r.transfer.snapshot())
    }
    fn cancel(&self) -> Result<Progress> {
        let jobs = lock(&self.packages.transfers)?;
        let mut active = None;
        for release in jobs.entries.values() {
            if matches!(
                release.transfer.snapshot()?.state,
                TransferState::Downloading | TransferState::Verifying | TransferState::Installing
            ) {
                if active.is_some() {
                    return Err(Error::new(
                        "ambiguous",
                        "Choose a specific download to cancel",
                    ));
                }
                active = Some(release);
            }
        }
        active
            .or(jobs.last.as_ref())
            .map_or_else(|| Ok(Progress::default()), |r| r.transfer.cancel())
    }
    fn uninstall(&self, version: &str) -> Result<()> {
        self.uninstall_confirmed(version, None).map(drop)
    }
    fn uninstall_confirmed(&self, v: &str, identity: Option<&str>) -> Result<Option<String>> {
        let packages = &self.packages;
        let identity = identity
            .ok_or_else(|| Error::new("ownership", "Confirm the selected Node installation"))?;
        let release = packages.release(v)?;
        let local = packages.local()?;
        let bin = local
            .versions
            .into_iter()
            .find(|row| row.version == v && row.removal_identity.as_deref() == Some(identity))
            .ok_or_else(|| Error::new("ownership", "Node installation changed since confirmation"))?
            .bin;
        if local.legacy_current.as_ref() == Some(&bin) {
            return Err(Error::new(
                "running",
                "Switch the active Node version before removing it",
            ));
        }
        let root = packages
            .owner
            .path
            .parent()
            .ok_or_else(|| Error::new("path", "Missing application root"))?;
        self.while_runtime_idle(&bin, || {
            command_env::while_unbound(root, &bin, || {
                release.remove(
                    &packages.owner,
                    &packages.removal,
                    v,
                    Some(identity),
                    |_, verify| verify(),
                )
            })
        })
    }
}

#[derive(Deserialize, Serialize, Default)]
#[serde(rename_all = "lowercase")]
enum Selection {
    #[default]
    Default,
    Fnm,
    Nvm,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Choice {
    tool: Option<Selection>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Query {
    version: String,
    cancel: bool,
}
#[derive(Serialize)]
struct Update {
    state: TransferState,
    percent: Option<f64>,
    error: Option<String>,
    warning: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

impl NodeModule {
    pub(super) fn version_operations(&self) -> [ModuleOperation<'_>; 3] {
        [
            ModuleOperation::new("localVersions", |_: Empty| self.packages.local()),
            ModuleOperation::new("currentNodeTool", |q: Choice| {
                let _guard = lock(&self.preferences_lock)?;
                let root = self.projects.root();
                if let Some(profile) = root
                    .parent()
                    .filter(|p| flyenv_core::user_config::supports(p))
                {
                    use flyenv_core::user_config;
                    if let Some(tool) = q.tool {
                        user_config::edit(profile, |data| {
                            user_config::set(
                                data,
                                &["setup", "currentNodeTool"],
                                serde_json::json!(&tool),
                            )
                        })?;
                        return Ok(tool);
                    }
                    if let Some(data) = user_config::read(profile)? {
                        return Ok(Selection::deserialize(&data["setup"]["currentNodeTool"])
                            .unwrap_or_default());
                    }
                }
                let name = "currentNodeTool.json";
                if root.join(name).is_symlink() {
                    return Err(Error::new("ownership", "Invalid tool setting"));
                }
                match q.tool {
                    Some(tool) => preferences::write(root, name, tool),
                    None => preferences::read::<Selection>(root, name),
                }
                .map_err(|e| Error::new("preferences", e))
            }),
            ModuleOperation::new("versionProgress", |q: Query| {
                let jobs = lock(&self.packages.transfers)?;
                let release = jobs
                    .entries
                    .get(&q.version)
                    .ok_or_else(|| Error::new("missing", "No transfer for this release"))?;
                let p = if q.cancel {
                    release.transfer.cancel()?
                } else {
                    release.transfer.snapshot()?
                };
                Ok(Update {
                    state: p.state,
                    percent: p.percent,
                    error: p.error,
                    warning: p.warning,
                })
            }),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{MetadataExt, symlink};

    #[test]
    fn recovers_owned_transfer_only() {
        let temp = tempfile::tempdir().unwrap();
        let owner = ManagedDirectory::open(temp.path(), "node").unwrap();
        let root = owner
            .create_subdirectory(Path::new(Node::DIRECTORY))
            .unwrap();
        let staging = root.join(".transfer-test");
        fs::create_dir(&staging).unwrap();
        fs::write(staging.join(Node::STAGING_MARKER.unwrap()), "").unwrap();
        let cache = owner.path.join("cached");
        fs::write(&cache, "data").unwrap();
        fs::hard_link(&cache, staging.join("download.tar.xz")).unwrap();
        let foreign = root.join(".transfer-unknown");
        fs::create_dir(&foreign).unwrap();
        symlink(&owner.path, root.join(".transfer-link")).unwrap();
        Packages::new(&owner).unwrap();
        assert_eq!(cache.metadata().unwrap().nlink(), 1);
        assert!(!staging.exists());
        assert!(foreign.exists() && root.join(".transfer-link").is_symlink());
    }
}
