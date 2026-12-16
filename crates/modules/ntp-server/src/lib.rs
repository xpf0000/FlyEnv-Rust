//! Native adapter for the installed official NTP Server plugin.
#![cfg(target_os = "macos")]
mod discovery;
mod document;
mod packages;
mod releases;
mod service;

use flyenv_core::{service::OwnedService, version_preferences};
use flyenv_module_api::{
    module::{
        ConfigProvider, InstallationProvider, LogProvider, ModuleManifest, ModuleOperation,
        ServiceProvider, SoftwareModule, VersionProvider,
    },
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{ServiceAction, ServiceStatus},
};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "ntp-server",
    capabilities: &["installations", "service", "config", "logs", "versions"],
};

pub struct NtpModule {
    owner: ManagedDirectory,
    root_identity: (u64, u64),
    packages: packages::Packages,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    files: Mutex<()>,
}
fn identity(meta: &fs::Metadata) -> (u64, u64) {
    use std::os::unix::fs::MetadataExt;
    (meta.dev(), meta.ino())
}
impl NtpModule {
    fn check_root(&self) -> Result<()> {
        let dir = &self.owner.path;
        if dir.canonicalize()? != *dir || identity(&dir.symlink_metadata()?) != self.root_identity {
            return Err(Error::new("ownership", "NTP service directory changed"));
        }
        let current = flyenv_core::files::checked_private_file(&dir.join("instance.lock"), dir)?;
        if identity(&current.metadata()?) != identity(&self.owner.lease.metadata()?) {
            return Err(Error::new("ownership", "NTP service lock changed"));
        }
        Ok(())
    }

    pub fn new(root: &Path) -> Result<Self> {
        let owner = ManagedDirectory::open(root, MANIFEST.type_flag)?;
        owner.mark_initialized()?;
        Ok(Self {
            root_identity: identity(&owner.path.metadata()?),
            owner,
            packages: Default::default(),
            operation: Default::default(),
            service: Default::default(),
            files: Default::default(),
        })
    }
}
impl VersionPreferencesProvider for NtpModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        self.check_root()?;
        version_preferences::read(&self.owner.path)
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        self.check_root()?;
        version_preferences::save(&self.owner.path, value, |bin| {
            self.verified_version(bin).map(|_| true)
        })
    }
}
impl SoftwareModule for NtpModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }
    fn versions(&self) -> Option<&dyn VersionProvider> {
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
    fn managed_files(
        &self,
        _version: Option<&str>,
        _bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        self.check_root()?;
        let names: &[&str] = if logs {
            &document::LOGS
        } else {
            &[document::CONFIG]
        };
        Ok(names
            .iter()
            .map(|&name| (name.into(), self.owner.path.join(name)))
            .collect())
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Empty {}
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Transfer {
            version: String,
        }
        vec![
            ModuleOperation::new("transfers", |_: Empty| self.transfer_progress()),
            ModuleOperation::new("cancelTransfer", |args: Transfer| {
                self.cancel_transfer(&args.version)
            }),
        ]
    }
    fn shutdown(&self) -> Result<()> {
        let downloads = self.packages.shutdown();
        let _guard = lock(&self.operation)?;
        self.stop(ServiceAction::Stop).and(downloads)
    }
}
impl Drop for NtpModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
