//! Package management never imports plugin entry points or grants bridge access.
#[cfg(target_os = "macos")]
mod archive;
#[cfg(target_os = "macos")]
mod audit;
#[cfg(target_os = "macos")]
mod changes;
#[cfg(target_os = "macos")]
pub(crate) mod memory;
#[cfg(target_os = "macos")]
mod retrieve;
#[cfg(target_os = "macos")]
mod runtime;
#[cfg(target_os = "macos")]
pub(crate) mod shortcuts;
#[cfg(target_os = "macos")]
pub(crate) mod workers;
use crate::registry::ModuleRegistry;
use flyenv_shared::Result;
use serde::Serialize;
use std::path::Path;

#[cfg(unix)]
mod disk;
#[cfg(unix)]
mod inspect;
#[cfg(unix)]
mod manifest;
#[cfg(target_os = "macos")]
mod market;
#[cfg(target_os = "macos")]
mod state;

#[derive(Serialize, Default)]
pub(crate) struct Report {
    items: Vec<Item>,
    diagnostics: Vec<Diagnostic>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Item {
    id: String,
    name: String,
    version: String,
    module: String,
    api_version: u8,
    relative_path: String,
    enabled_preference: Option<bool>,
    eligibility: &'static str,
    executable: bool,
}
#[derive(Serialize)]
struct Diagnostic {
    path: String,
    message: String,
}

pub(crate) struct Catalog {
    #[cfg(target_os = "macos")]
    operations: changes::Operations,
    #[cfg(target_os = "macos")]
    runtime: runtime::Runtime,
    #[cfg(unix)]
    root: disk::Anchor,
}

impl Catalog {
    #[cfg(target_os = "macos")]
    pub(crate) fn visible_modules(&self, registry: &ModuleRegistry) -> Result<Vec<String>> {
        Ok(self
            .inspect_report(registry)?
            .items
            .into_iter()
            .filter(|item| item.executable && item.enabled_preference != Some(false))
            .map(|item| item.module)
            .collect())
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn version_modules(&self, registry: &ModuleRegistry) -> Result<Vec<String>> {
        Ok(self
            .visible_modules(registry)?
            .into_iter()
            .filter(|id| self.runtime.services.slot(id).is_some())
            .collect())
    }

    pub(crate) fn open(profile: &Path) -> Self {
        #[cfg(target_os = "macos")]
        {
            Self::with_anchor(profile, disk::Anchor::for_profile(profile))
        }
        #[cfg(not(target_os = "macos"))]
        {
            Self::new(profile)
        }
    }

    // A caller supplying a registry owns a private installation, even if its
    // profile path happens to coincide with the desktop profile.
    pub(crate) fn new(profile: &Path) -> Self {
        #[cfg(target_os = "macos")]
        {
            Self::with_anchor(profile, disk::Anchor::new(profile))
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            Self {
                root: disk::Anchor::new(profile),
            }
        }
        #[cfg(not(unix))]
        {
            let _ = profile;
            Self {}
        }
    }

    #[cfg(target_os = "macos")]
    fn with_anchor(profile: &Path, root: disk::Anchor) -> Self {
        Self {
            runtime: runtime::Runtime::new(profile, root.path()),
            operations: Default::default(),
            root,
        }
    }

    pub(crate) fn read(&self, registry: &ModuleRegistry) -> Result<Report> {
        let report = self.inspect_report(registry)?;
        #[cfg(target_os = "macos")]
        self.reconcile_services(registry, &report)?;
        Ok(report)
    }
    fn inspect_report(&self, registry: &ModuleRegistry) -> Result<Report> {
        #[cfg(unix)]
        {
            self.root.inspect(|dir| {
                let mut report = inspect::scan(dir, registry)?;
                #[cfg(target_os = "macos")]
                {
                    self.runtime.annotate(dir, &mut report)?;
                    shortcuts::annotate(dir, &mut report)?;
                    self.runtime.services.annotate(dir, &mut report)?;
                }
                Ok(report)
            })
        }
        #[cfg(not(unix))]
        {
            let _ = registry;
            Err(flyenv_shared::Error::new(
                "unsupported_platform",
                "Private plugin directory identity checks are unavailable on this platform",
            ))
        }
    }
}

#[cfg(target_os = "macos")]
mod services;
#[cfg(target_os = "macos")]
pub(crate) use services::desktop_preference;

impl Catalog {
    pub(crate) fn with_registry<T>(
        &self,
        builtins: &ModuleRegistry,
        id: &str,
        run: impl FnOnce(&ModuleRegistry) -> Result<T>,
    ) -> Result<T> {
        #[cfg(target_os = "macos")]
        if let Some(slot) = self.runtime.services.slot(id) {
            return self.service_request(builtins, id, slot, run);
        }
        let _ = id;
        run(builtins)
    }
}
