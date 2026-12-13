//! SDKMAN's existing Java, Maven and Gradle releases, read from an isolated catalog snapshot.
#[cfg(unix)]
mod actions;
mod catalog;
#[cfg(unix)]
mod snapshot;

use flyenv_module_api::module::{ModuleManifest, ModuleOperation, SoftwareModule};
use flyenv_platform::version_cache::VersionCache;
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "sdkman",
    capabilities: &["terminal"],
};

pub struct SdkmanModule {
    #[cfg(unix)]
    cache: Arc<VersionCache>,
    #[cfg(unix)]
    actions: actions::Actions,
    #[cfg(target_os = "macos")]
    packages: Arc<flyenv_core::package_manager::homebrew::HomebrewCoordinator>,
}

#[derive(Clone, Copy, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "lowercase")]
pub enum Candidate {
    Java,
    Maven,
    Gradle,
}

impl Candidate {
    #[cfg(unix)]
    fn name(self) -> &'static str {
        match self {
            Self::Java => "java",
            Self::Maven => "maven",
            Self::Gradle => "gradle",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    candidate: Candidate,
}

#[derive(Serialize)]
struct Catalog {
    available: bool,
    entries: Vec<catalog::Row>,
}

impl SdkmanModule {
    pub fn new(
        cache: Arc<VersionCache>,
        terminals: Arc<flyenv_terminal::TerminalManager>,
        #[cfg(target_os = "macos")] packages: Arc<
            flyenv_core::package_manager::homebrew::HomebrewCoordinator,
        >,
    ) -> Self {
        #[cfg(not(unix))]
        let _ = (cache, terminals);
        Self {
            #[cfg(unix)]
            cache,
            #[cfg(unix)]
            actions: actions::Actions::new(terminals),
            #[cfg(target_os = "macos")]
            packages,
        }
    }

    fn list(&self, request: Request) -> Result<Catalog> {
        #[cfg(unix)]
        {
            let revision = self.actions.begin(request.candidate)?;
            let Some(root) = snapshot::installed_root()? else {
                return Ok(Catalog {
                    available: false,
                    entries: vec![],
                });
            };
            let output = snapshot::read_catalog(&root, request.candidate, &self.cache)?;
            let entries = catalog::parse(request.candidate, &output.text);
            if entries.is_empty() {
                return Err(Error::new(
                    "sdkmanCatalog",
                    "SDKMAN did not return a version list",
                ));
            }
            self.actions.catalog(
                request.candidate,
                root,
                revision,
                output,
                entries
                    .iter()
                    .map(|row| (row.identifier.clone(), row.installed)),
            )?;
            Ok(Catalog {
                available: true,
                entries,
            })
        }
        #[cfg(not(unix))]
        {
            let _ = request.candidate;
            Err(Error::new(
                "platform",
                "SDKMAN is unavailable on this platform",
            ))
        }
    }
}

impl SoftwareModule for SdkmanModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }

    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        let catalog = ModuleOperation::new("catalog", |request: Request| self.list(request));
        #[cfg(unix)]
        {
            vec![
                catalog,
                #[cfg(target_os = "macos")]
                ModuleOperation::new("installManager", |request: actions::Setup| {
                    self.actions.install_manager(request, &self.packages)
                }),
                ModuleOperation::new("open", |request: actions::Request| {
                    self.actions.open(request, &self.cache)
                }),
            ]
        }
        #[cfg(not(unix))]
        vec![catalog]
    }
}
