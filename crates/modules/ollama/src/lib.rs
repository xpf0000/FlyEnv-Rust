//! macOS Ollama discovery, official releases and owned service.
#![cfg(target_os = "macos")]

mod archive;
mod discovery;
mod document;
mod models;
mod releases;
mod service;
use flyenv_module_api::package_catalog::{BrewLookup, CatalogSpec};

use flyenv_core::{
    download::{Progress, managed_zip::Packages},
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
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "ollama",
    capabilities: &[
        "installations",
        "service",
        "config",
        "logs",
        "versions",
        "packageCatalog",
        "terminal",
    ],
};

pub struct OllamaModule {
    owner: ManagedDirectory,
    terminals: Arc<flyenv_terminal::TerminalManager>,
    model_session: Mutex<Option<(u64, PathBuf)>>,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    packages: Packages<releases::OllamaRelease>,
    verified: Mutex<BTreeMap<PathBuf, discovery::Installed>>,
    files: Mutex<()>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    runtime: Mutex<Option<service::Runtime>>,
}

impl OllamaModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
        terminals: Arc<flyenv_terminal::TerminalManager>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, MANIFEST.type_flag)?;
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            terminals,
            model_session: Default::default(),
            cache,
            environment,
            scans: Default::default(),
            packages: Default::default(),
            verified: Default::default(),
            files: Default::default(),
            operation: Default::default(),
            service: Default::default(),
            runtime: Default::default(),
        })
    }

    // Polling status and log reads stay inexpensive. Authorize all companion
    // binaries, aliases and libraries immediately before executing a managed CLI.
    fn check_bundle(&self, bin: &Path) -> Result<()> {
        use flyenv_core::download::managed_zip::{Publisher, RECEIPT};
        use flyenv_core::files::{checked_private_file, import_config};
        use releases::OllamaRelease;
        let packages = self.owner.path.join(OllamaRelease::DIRECTORY);
        if !bin.starts_with(&packages) {
            return Ok(());
        }
        if !Packages::<OllamaRelease>::owned_bin(&packages, bin) {
            return Err(Error::new(
                "ownership",
                "Ollama installation receipt changed",
            ));
        }
        let dir = bin
            .parent()
            .ok_or_else(|| Error::new("ownership", "Missing Ollama directory"))?;
        let receipt = checked_private_file(&dir.join(RECEIPT), dir)?;
        let data: serde_json::Value = serde_json::from_str(&import_config(&receipt)?)
            .map_err(|e| Error::new("ownership", e))?;
        OllamaRelease::check_resources(dir, data["resources"].as_str())
    }
    fn verified_installation(&self, bin: &Path) -> Result<discovery::Installed> {
        let verified = lock(&self.verified)?;
        let installation = verified
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a verified Ollama installation"))?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&installation.fingerprint)
        {
            return Err(Error::new(
                "selection",
                "The Ollama executable changed. Refresh installed versions.",
            ));
        }
        Ok(installation.clone())
    }

    fn selected_installation(&self) -> Result<Option<discovery::Installed>> {
        let selected = self.get_preferences()?.selected;
        if selected.is_empty() {
            return Ok(None);
        }
        self.verified_installation(Path::new(&selected)).map(Some)
    }

    fn remove(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        self.packages.remove(
            &self.owner,
            &self.operation,
            version,
            identity,
            |directory, verify| {
                self.require_models_idle(Some(directory))?;
                let active = self.status()?;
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
                            "Stop Ollama before removing this version",
                        ));
                    }
                    verify()?;
                    self.stop_service(ServiceAction::Stop)?;
                }
                Ok(())
            },
        )
    }
}

impl SoftwareModule for OllamaModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn service(&self) -> Option<&dyn ServiceProvider> {
        Some(self)
    }
    fn managed_files(
        &self,
        _version: Option<&str>,
        _bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        if !logs {
            return Ok([document::CONFIG_FILE, document::DEFAULT_FILE]
                .into_iter()
                .map(|name| (name.into(), self.owner.path.join(name)))
                .collect());
        }
        let root = &self.owner.path;
        if !root.try_exists()? {
            return Ok(Vec::new());
        }
        if root.canonicalize()? != *root {
            return Err(Error::new("ownership", root.display()));
        }
        let mut files = Vec::new();
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            let filename = entry.file_name();
            let Some(name) = filename.to_str().and_then(|s| s.strip_suffix(".log")) else {
                continue;
            };
            if name.strip_prefix("ollama-").is_some_and(|suffix| {
                suffix.ends_with("-start-out") || suffix.ends_with("-start-error")
            }) && entry.file_type()?.is_file()
            {
                files.push((name.to_owned(), entry.path()));
            }
        }
        Ok(files)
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

    fn package_catalog(&self) -> Option<CatalogSpec> {
        Some(CatalogSpec {
            package: "ollama",
            port_package: None,
            brew_lookup: BrewLookup::Direct,
            row_actions: true,
            official_brew: None,
            port_description: "",
            port_version: None,
            port_companions: None,
        })
    }

    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        self.model_operations()
    }

    fn shutdown(&self) -> Result<()> {
        let transfer = self.packages.transfer.shutdown(Duration::from_secs(5));
        let _operation = lock(&self.operation)?;
        {
            let mut session = lock(&self.model_session)?;
            if let Some((id, _)) = *session {
                if self
                    .terminals
                    .running(id)
                    .map_err(|e| Error::new("terminal", e))?
                    .is_some()
                {
                    self.terminals
                        .close(id)
                        .map_err(|e| Error::new("terminal", e))?;
                }
                *session = None;
            }
        }
        self.stop_service(ServiceAction::Stop)?;
        transfer
    }
}

impl Drop for OllamaModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

impl VersionPreferencesProvider for OllamaModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }

    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        version_preferences::save(&self.owner.path, value, |path| {
            self.verified_installation(path).map(|_| true)
        })
    }
}

impl VersionProvider for OllamaModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        self.packages.catalog(&self.owner)
    }
    fn install(&self, version: &str) -> Result<Progress> {
        self.packages.install(&self.owner, version)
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
        match self.remove(version, None)? {
            Some(warning) => Err(Error::new("cleanup", warning)),
            None => Ok(()),
        }
    }

    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let identity = identity
            .ok_or_else(|| Error::new("ownership", "Refresh the release before removal"))?;
        self.remove(version, Some(identity))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flyenv_module_api::package_catalog::PackageSource;
    use std::os::unix::fs::symlink;

    fn fixture(root: &Path) -> Result<OllamaModule> {
        OllamaModule::new(
            root,
            Arc::new(VersionCache::new(root.into())),
            Arc::default(),
            Arc::default(),
        )
    }

    #[test]
    fn managed_files_lists_only_module_paths_without_initialization() -> Result<()> {
        let home = tempfile::tempdir()?;
        let module = fixture(home.path())?;
        let dir = &module.owner.path;
        let configs = module.managed_files(None, None, false)?;
        assert_eq!(
            configs,
            vec![
                ("ollama.conf".to_string(), dir.join("ollama.conf")),
                (
                    "ollama.conf.default".to_string(),
                    dir.join("ollama.conf.default")
                )
            ]
        );
        assert!(configs.iter().all(|(_, path)| !path.exists()));
        assert!(module.managed_files(None, None, true)?.is_empty());
        for name in [
            "ollama-2-start-out.log",
            "ollama-1-start-error.log",
            "other.log",
            "ollama-1-start-out.log.old",
            "other-start-out.log",
            "ollama-custom.log",
        ] {
            fs::write(dir.join(name), "")?;
        }
        fs::create_dir(dir.join("ollama-3-start-out.log"))?;
        let mut logs = module.managed_files(Some("1"), None, true)?;
        logs.sort();
        assert_eq!(
            logs,
            vec![
                (
                    "ollama-1-start-error".to_string(),
                    dir.join("ollama-1-start-error.log")
                ),
                (
                    "ollama-2-start-out".to_string(),
                    dir.join("ollama-2-start-out.log")
                )
            ]
        );
        Ok(())
    }

    #[test]
    fn config_round_trips_quoted_paths_and_retains_user_edits() -> Result<()> {
        let root = tempfile::Builder::new().prefix("测试 ' \" \\ ").tempdir()?;
        let module = fixture(root.path())?;
        let config = module.read_target("config")?;
        assert!(config.text.is_empty());
        assert_eq!(
            module.default_text()?.as_deref(),
            Some(config.text.as_str())
        );
        assert_eq!(
            fs::read_to_string(module.owner.path.join("ollama.conf.default"))?,
            config.text
        );
        let custom = "# custom\nOLLAMA_KEEP_ALIVE=5m\nEXTRA=a=b";
        module.save(custom, &config.revision)?;
        assert!(module.save("# stale", &config.revision).is_err());
        assert_eq!(module.read()?.text, custom);
        fs::remove_file(module.owner.path.join("ollama.conf.default"))?;
        assert_eq!(module.read()?.text, custom);
        let default = module.owner.path.join("ollama.conf.default");
        assert!(!default.exists());
        symlink(root.path().join("missing"), &default)?;
        assert_eq!(module.read()?.text, custom);
        assert!(module.default_text().is_err());
        fs::remove_file(&default)?;
        assert!(!root.path().join("missing").exists());
        fs::write(&default, "OLLAMA_DEBUG=1")?;
        assert_eq!(module.default_text()?.as_deref(), Some("OLLAMA_DEBUG=1"));
        fs::remove_file(default)?;
        assert!(module.default_text()?.is_none());
        Ok(())
    }

    #[test]
    fn refuses_config_link_and_only_lists_brew() -> Result<()> {
        let root = tempfile::tempdir()?;
        let module = fixture(root.path())?;
        let external = root.path().join("external");
        fs::write(&external, "private")?;
        symlink(&external, module.owner.path.join("ollama.conf"))?;
        assert!(module.read().is_err());
        assert_eq!(fs::read_to_string(external)?, "private");
        let catalog = module.package_catalog().unwrap();
        assert!(catalog.supports(PackageSource::Brew));
        assert!(!catalog.supports(PackageSource::Port));
        assert!(catalog.official_brew.is_none());
        assert!(module.model_target(true).is_err());
        assert!(!module.read_log("start-error", None)?.exists);
        assert!(module.read_log("start-out", None).is_err());
        Ok(())
    }

    #[test]
    fn log_clear_tracks_selected_version_and_rejects_replaced_files() -> Result<()> {
        use std::io::Write;
        let root = tempfile::tempdir()?;
        let module = fixture(root.path())?;
        let bin = root.path().canonicalize()?.join("ollama-bin");
        fs::write(&bin, "fixture")?;
        lock(&module.verified)?.insert(
            bin.clone(),
            discovery::Installed {
                version: "0.14.3".into(),
                fingerprint: Fingerprint::read(&bin)?,
            },
        );
        module.save_preferences(VersionPreferences {
            selected: bin.display().to_string(),
            ..Default::default()
        })?;
        let config = module.read()?;
        module.save("OLLAMA_HOST=127.0.0.1:45100", &config.revision)?;
        let (selected, env) = module.model_target(false)?;
        assert_eq!(selected, bin);
        assert_eq!(env["OLLAMA_HOST"], "127.0.0.1:45100");
        assert!(module.model_target(true).is_err());
        let (mut out, mut err) = module.open_logs("0.14.3")?;
        writeln!(out, "output")?;
        writeln!(err, "failure")?;
        let log = module.read_log("start-error", None)?;
        assert_eq!(log.text, "failure\n");
        let id = log.cursor.unwrap().id;
        fs::rename(&log.path, log.path.with_extension("old"))?;
        fs::write(&log.path, "next")?;
        assert!(module.clear_confirmed("start-error", &id).is_err());
        let current = module.read_log("start-error", None)?;
        assert_eq!(current.text, "next");
        module.clear_confirmed("start-error", &current.cursor.unwrap().id)?;
        assert_eq!(fs::metadata(&log.path)?.len(), 0);
        fs::write(&bin, "different executable")?;
        assert!(module.read_log("start-error", None).is_err());
        assert!(module.model_target(false).is_err());
        Ok(())
    }
}
