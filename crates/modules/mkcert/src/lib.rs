//! Local HTTPS certificates and mkcert distributions on macOS.
#![cfg(target_os = "macos")]

mod batch;
mod provider;
mod releases;
mod task;

use flyenv_module_api::{
    module::{
        InstallationProvider, ModuleManifest, ModuleOperation, SoftwareModule, VersionProvider,
    },
    package_catalog::{BrewLookup, CatalogSpec},
    preferences::VersionPreferencesProvider,
};
use flyenv_platform::{discovery_env::DiscoveryEnvironment, version_cache::VersionCache};
use flyenv_shared::{Error, Result, lock};
use flyenv_terminal::TerminalManager;
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex},
    time::Duration,
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "mkcert",
    capabilities: &["installations", "versions", "packageCatalog", "terminal"],
};

#[derive(Serialize, Clone)]
pub struct Site {
    pub id: String,
    pub revision: String,
    pub name: String,
    #[serde(skip)]
    pub domains: Vec<String>,
    pub cert: PathBuf,
    pub key: PathBuf,
}

pub type Load = Arc<dyn Fn() -> Result<Vec<Site>> + Send + Sync>;
pub type Enable = Arc<dyn Fn(&Site) -> Result<()> + Send + Sync>;

pub struct MkCertModule {
    provider: provider::Provider,
    terminals: Arc<TerminalManager>,
    load: Load,
    enable: Enable,
    tasks: Mutex<task::Tasks>,
    root: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selected {
    bin: PathBuf,
}
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Location {
    Caroot,
    Cert,
    Key,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reveal {
    kind: Location,
    bin: PathBuf,
    id: String,
}

impl MkCertModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
        terminals: Arc<TerminalManager>,
        load: Load,
        enable: Enable,
    ) -> Result<Self> {
        Ok(Self {
            provider: provider::Provider::new(root, cache, environment)?,
            terminals,
            load,
            enable,
            tasks: Default::default(),
            root: root.canonicalize()?,
        })
    }

    fn ca_root(&self, bin: &Path) -> Result<PathBuf> {
        let selected = self.provider.verified_bin(bin)?;
        let output = flyenv_platform::command::command_output(
            Command::new(&selected)
                .current_dir(&self.root)
                .arg("-CAROOT"),
            Duration::from_secs(8),
        )?;
        let path = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim());
        if !output.status.success() || !path.is_absolute() {
            return Err(Error::new("mkcert", "Cannot determine the CA root"));
        }
        Ok(path)
    }

    fn reveal(&self, request: Reveal) -> Result<bool> {
        let mut open = Command::new("/usr/bin/open");
        let path = match request.kind {
            Location::Caroot => self.ca_root(&request.bin)?,
            kind => {
                open.arg("-R");
                let site = (self.load)()?
                    .into_iter()
                    .find(|s| s.id == request.id)
                    .ok_or_else(|| Error::new("missing", "Site no longer exists"))?;
                if matches!(kind, Location::Cert) {
                    site.cert
                } else {
                    site.key
                }
            }
        };
        if !path.is_absolute()
            || !path.try_exists()?
            || !flyenv_platform::command::command_output(open.arg(path), Duration::from_secs(8))?
                .status
                .success()
        {
            return Err(Error::new("path", "Cannot reveal the certificate location"));
        }
        Ok(true)
    }
}

impl SoftwareModule for MkCertModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(&self.provider)
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(&self.provider)
    }
    fn versions(&self) -> Option<&dyn VersionProvider> {
        Some(&self.provider)
    }
    fn shutdown(&self) -> Result<()> {
        let stopped = lock(&self.tasks)?.shutdown(self);
        let download = self.provider.shutdown();
        stopped.and(download)
    }
    fn package_catalog(&self) -> Option<CatalogSpec> {
        Some(CatalogSpec {
            package: "mkcert",
            brew_lookup: BrewLookup::Direct,
            port_package: None,
            official_brew: None,
            port_description: "",
            port_version: None,
            port_companions: None,
            row_actions: true,
        })
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("sites", |_: Empty| (self.load)()),
            ModuleOperation::new("caRoot", |request: Selected| self.ca_root(&request.bin)),
            ModuleOperation::new("reveal", |request| self.reveal(request)),
            ModuleOperation::new("prepare", |request| {
                lock(&self.tasks)?.prepare(self, request)
            }),
            ModuleOperation::new("discard", |request| lock(&self.tasks)?.discard(request)),
            ModuleOperation::new("openTerminal", |request| {
                lock(&self.tasks)?.open(self, request)
            }),
            ModuleOperation::new("finish", |request| lock(&self.tasks)?.finish(self, request)),
            ModuleOperation::new("confirm", |request| {
                lock(&self.tasks)?.confirm(self, request)
            }),
        ]
    }
}
