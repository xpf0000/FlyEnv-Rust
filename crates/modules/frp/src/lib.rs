//! Native adapter for the installed official FRP plugins.
#![cfg(target_os = "macos")]
mod discovery;
mod document;
mod operations;
mod packages;
mod profiles;
mod proxy;
mod releases;
mod server;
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

pub mod frpc {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "frpc",
        capabilities: &["installations", "service", "config", "logs", "versions"],
    };
}
pub mod frps {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "frps",
        capabilities: &["installations", "service", "config", "logs", "versions"],
    };
}
pub struct FrpModule<const CLIENT: bool> {
    chinese: Box<dyn Fn() -> bool + Send + Sync>,
    owner: ManagedDirectory,
    root_identity: (u64, u64),
    packages: packages::Packages<CLIENT>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    capture: Mutex<Option<flyenv_core::service_output::Capture>>,
    files: Mutex<()>,
}
fn identity(meta: &fs::Metadata) -> (u64, u64) {
    use std::os::unix::fs::MetadataExt;
    (meta.dev(), meta.ino())
}
impl<const CLIENT: bool> FrpModule<CLIENT> {
    fn check_root(&self) -> Result<()> {
        let dir = &self.owner.path;
        if dir.canonicalize()? != *dir || identity(&dir.symlink_metadata()?) != self.root_identity {
            return Err(Error::new("ownership", "FRP service directory changed"));
        }
        let current = flyenv_core::files::checked_private_file(&dir.join("instance.lock"), dir)?;
        if identity(&current.metadata()?) != identity(&self.owner.lease.metadata()?) {
            return Err(Error::new("ownership", "FRP service lock changed"));
        }
        Ok(())
    }

    pub fn new(root: &Path) -> Result<Self> {
        Self::with_locale(root, || false)
    }
    pub fn with_locale(
        root: &Path,
        chinese: impl Fn() -> bool + Send + Sync + 'static,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, if CLIENT { "frpc" } else { "frps" })?;
        owner.mark_initialized()?;
        Ok(Self {
            root_identity: identity(&owner.path.metadata()?),
            owner,
            chinese: Box::new(chinese),
            packages: Default::default(),
            operation: Default::default(),
            service: Default::default(),
            capture: Default::default(),
            files: Default::default(),
        })
    }
}
impl<const CLIENT: bool> VersionPreferencesProvider for FrpModule<CLIENT> {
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
impl<const CLIENT: bool> SoftwareModule for FrpModule<CLIENT> {
    fn manifest(&self) -> ModuleManifest {
        if CLIENT {
            frpc::MANIFEST
        } else {
            frps::MANIFEST
        }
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
        self.documents(logs)
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        self.routes()
    }
    fn shutdown(&self) -> Result<()> {
        let downloads = self.packages.shutdown();
        let _guard = lock(&self.operation)?;
        self.stop(ServiceAction::Stop).and(downloads)
    }
}
impl<const CLIENT: bool> Drop for FrpModule<CLIENT> {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

// During fork/exec a subprocess can briefly keep a test listener alive,
// even with close-on-exec. Isolate only the two affected fixtures.
#[cfg(test)]
static PORT_TEST: Mutex<()> = Mutex::new(());
