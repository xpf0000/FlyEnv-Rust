//! Temporal Server and the CLI dev server have separate installations, data and processes.
#![cfg(any(unix, windows))]

mod bootstrap;
mod discovery;
mod document;
mod panel;
mod panel_release;
mod releases;
mod runtime_config;
mod service;

use flyenv_core::{
    download::{
        Progress,
        managed_zip::{Packages, Publisher},
    },
    service::OwnedService,
    version_preferences,
};
use flyenv_module_api::{
    download::ReleaseInfo,
    module::{
        ConfigProvider, InstallationProvider, LogProvider, ModuleManifest, ModuleOperation,
        ServiceProvider, SoftwareModule, VersionProvider,
    },
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{Phase, ServiceAction},
};
use flyenv_platform::{
    discovery_env::DiscoveryEnvironment,
    scan::ScanControl,
    version_cache::{Fingerprint, VersionCache},
};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
#[cfg(any(unix, test))]
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

pub use releases::{Cli, Server};

mod server_manifest {
    use super::ModuleManifest;

    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "temporal",
        capabilities: &["installations", "service", "config", "logs", "versions"],
    };
}
mod cli_manifest {
    use super::ModuleManifest;

    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "temporal-cli",
        capabilities: &["installations", "service", "config", "logs", "versions"],
    };
}
pub use cli_manifest::MANIFEST as CLI_MANIFEST;
pub use server_manifest::MANIFEST as SERVER_MANIFEST;

pub trait Distribution: Publisher {
    const MANIFEST: ModuleManifest;
    const NAME: &'static str;
    const VERSION_CACHE_KEY: &'static str;
    const DEV_SERVER: bool;
}
impl Distribution for Server {
    const MANIFEST: ModuleManifest = SERVER_MANIFEST;
    const NAME: &'static str = "Temporal";
    const VERSION_CACHE_KEY: &'static str = "temporal/version/1";
    const DEV_SERVER: bool = false;
}
impl Distribution for Cli {
    const MANIFEST: ModuleManifest = CLI_MANIFEST;
    const NAME: &'static str = "Temporal CLI";
    const VERSION_CACHE_KEY: &'static str = "temporal-cli/version/1";
    const DEV_SERVER: bool = true;
}

pub struct TemporalModule<D: Distribution> {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    packages: Packages<D>,
    verified: Mutex<BTreeMap<PathBuf, discovery::InstallationIdentity>>,
    files: Mutex<()>,
    operation: Arc<Mutex<()>>,
    service: Arc<Mutex<OwnedService>>,
    runtime: Mutex<Option<service::Runtime>>,
    namespace: Mutex<Option<service::Bootstrap>>,
    panel: Option<panel::Panel>,
}

impl<D: Distribution> TemporalModule<D> {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, D::MANIFEST.type_flag)?;
        #[cfg(unix)]
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        #[cfg(windows)]
        flyenv_platform::paths::check_profile(&owner.path)?;
        let panel = if D::DEV_SERVER {
            None
        } else {
            Some(panel::Panel::new(&owner)?)
        };
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            cache,
            environment,
            panel,
            scans: Default::default(),
            packages: Packages::per_version(),
            verified: Default::default(),
            files: Default::default(),
            operation: Default::default(),
            service: Default::default(),
            runtime: Default::default(),
            namespace: Default::default(),
        })
    }

    fn desktop_preferences(&self) -> version_preferences::Runtime<'_> {
        version_preferences::runtime(&self.owner.path)
            .with_versions(&self.verified, |row| &row.version)
    }

    fn verified_installation(&self, bin: &Path) -> Result<discovery::InstallationIdentity> {
        let installations = lock(&self.verified)?;
        let expected = installations.get(bin).ok_or_else(|| {
            Error::new(
                "selection",
                format!("Select a verified {} installation", D::NAME),
            )
        })?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&expected.fingerprint)
        {
            return Err(Error::new(
                "selection",
                format!(
                    "{} installation changed. Refresh installed versions.",
                    D::NAME
                ),
            ));
        }
        Ok(expected.clone())
    }

    fn selected_installation(&self) -> Result<Option<discovery::InstallationIdentity>> {
        let pref = self.get_preferences()?;
        if pref.selected.is_empty() {
            return Ok(None);
        }
        self.verified_installation(Path::new(&pref.selected))
            .map(Some)
    }

    fn stop_panel(&self) -> Result<()> {
        self.panel.as_ref().map_or(Ok(()), panel::Panel::stop)
    }

    fn remove_package(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        self.packages.remove(
            &self.owner,
            &self.operation,
            version,
            identity,
            |dir, verify| {
                let active = self.status()?;
                if matches!(
                    active.state,
                    Phase::Starting | Phase::Running | Phase::Stopping
                ) && active.bin.as_ref().is_some_and(|bin| bin.starts_with(dir))
                {
                    if active.state != Phase::Running || identity.is_none() {
                        return Err(Error::new(
                            "running",
                            format!("Stop {} before removing it", D::NAME),
                        ));
                    }
                    verify()?;
                    self.stop_panel()?;
                    self.stop_service(ServiceAction::Stop)?;
                }
                Ok(())
            },
        )
    }
}

impl<D: Distribution> SoftwareModule for TemporalModule<D> {
    fn managed_files(
        &self,
        version: Option<&str>,
        _bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        let root = self.file_root()?;
        let Some(version) =
            version.filter(|v| !v.trim().is_empty() && !v.contains(['/', '\\', '\0']))
        else {
            return Ok(Vec::new());
        };
        if logs {
            let version = version.trim().replace(' ', "");
            let mut files = vec![
                (
                    "start-out".into(),
                    self.service_log_path(&root, &version, "out"),
                ),
                (
                    "start-error".into(),
                    self.service_log_path(&root, &version, "error"),
                ),
            ];
            if !D::DEV_SERVER {
                files.push((
                    "ui-start-out".into(),
                    root.join("temporal-ui-start-out.log"),
                ));
                files.push((
                    "ui-start-error".into(),
                    root.join("temporal-ui-start-error.log"),
                ));
            }
            return Ok(files);
        }
        if D::DEV_SERVER {
            let cli = root.join(format!("temporal-cli-v{version}.conf"));
            return Ok(vec![
                ("config".into(), cli.clone()),
                ("default".into(), document::default_path(&cli)),
            ]);
        }
        let dir = root.join("config");
        let server = dir.join(format!("temporal-v{version}.yaml"));
        let ui = dir.join("temporal-ui.yaml");
        Ok([
            ("config", server.clone()),
            ("default", document::default_path(&server)),
            ("ui", ui.clone()),
            ("ui-default", document::default_path(&ui)),
        ]
        .into_iter()
        .filter(|(_, path)| path.exists())
        .map(|(name, path)| (name.into(), path))
        .collect())
    }
    fn manifest(&self) -> ModuleManifest {
        D::MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn service(&self) -> Option<&dyn ServiceProvider> {
        Some(self)
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self)
    }
    fn versions(&self) -> Option<&dyn VersionProvider> {
        Some(self)
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }

    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Empty {}
        let mut operations = if D::DEV_SERVER {
            vec![ModuleOperation::new("webUrl", |_: Empty| {
                self.dev_web_url()
            })]
        } else {
            vec![ModuleOperation::new("openPanel", |_: Empty| {
                self.open_panel()
            })]
        };
        operations.extend(self.packages.transfer_operations(&self.owner));
        operations
    }

    fn shutdown(&self) -> Result<()> {
        let package = self.packages.shutdown_transfers(Duration::from_secs(5));
        let _operation = lock(&self.operation)?;
        self.stop_panel()?;
        self.stop_service(ServiceAction::Stop)?;
        package
    }
}

impl<D: Distribution> Drop for TemporalModule<D> {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

impl<D: Distribution> VersionPreferencesProvider for TemporalModule<D> {
    fn versioned_notes(&self) -> bool {
        true
    }
    fn get_preferences(&self) -> Result<VersionPreferences> {
        self.desktop_preferences().read()
    }

    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        self.desktop_preferences().save(value, |path| {
            Ok((
                self.verified_installation(path)?.version,
                version_preferences::installation_directory(path).to_owned(),
            ))
        })
    }
}

impl<D: Distribution> VersionProvider for TemporalModule<D> {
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
            Err(Error::new("cleanup", warning))
        } else {
            Ok(())
        }
    }

    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let identity = identity
            .ok_or_else(|| Error::new("ownership", "Refresh the release before removal"))?;
        self.remove_package(version, Some(identity))
    }
}

#[test]
fn managed_files_temporal_are_read_only() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let home = temp.path().canonicalize()?;
    let cache = Arc::new(VersionCache::new(home.join("versions")));
    let server = TemporalModule::<Server>::new(&home, cache.clone(), Default::default())?;
    let cli = TemporalModule::<Cli>::new(&home, cache, Default::default())?;
    let version = Some("1.28.3");
    assert!(server.managed_files(version, None, false)?.is_empty());
    let dir = server.owner.path.join("config");
    assert!(!dir.exists());
    fs::create_dir(&dir)?;
    fs::write(dir.join("temporal-v1.28.3.yaml"), [0xff])?;
    fs::write(dir.join("temporal-ui.yaml.default"), "")?;
    assert_eq!(
        server.managed_files(version, None, false)?,
        vec![
            ("config".to_string(), dir.join("temporal-v1.28.3.yaml")),
            (
                "ui-default".to_string(),
                dir.join("temporal-ui.yaml.default")
            )
        ]
    );
    let logs = server.managed_files(version, None, true)?;
    assert_eq!(logs.len(), 4);
    assert_eq!(
        logs[2].1,
        server.owner.path.join("temporal-ui-start-out.log")
    );
    assert!(cli.managed_files(None, None, false)?.is_empty());
    let files = cli.managed_files(version, None, false)?;
    assert_eq!(
        files[1].1,
        cli.owner.path.join("temporal-cli-v1.28.3.conf.default")
    );
    assert!(files.iter().all(|(_, p)| !p.exists()));
    let logs = cli.managed_files(version, None, true)?;
    assert_eq!(logs.len(), 2);
    assert_eq!(
        logs[0].1,
        cli.owner.path.join("temporal-cli-1.28.3-start-out.log")
    );
    Ok(())
}
