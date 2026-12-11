//! Discover local installation metadata on demand. Never read plugin source or register its code.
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
    #[cfg(unix)]
    root: disk::Anchor,
}

impl Catalog {
    pub(crate) fn new(root: &Path) -> Self {
        #[cfg(unix)]
        {
            Self {
                root: disk::Anchor::new(root),
            }
        }
        #[cfg(not(unix))]
        {
            let _ = root;
            Self {}
        }
    }
    pub(crate) fn read(&self, registry: &ModuleRegistry) -> Result<Report> {
        #[cfg(unix)]
        {
            self.root.inspect(|dir| inspect::scan(dir, registry))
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
