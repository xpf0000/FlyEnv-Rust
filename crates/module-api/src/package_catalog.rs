//! The declaration comes from the built-in module, never from a UI command line.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy)]
pub struct OfficialBrew {
    pub tap: &'static str,
    pub families: &'static [&'static str],
}

pub type PortFamily = (&'static str, fn(&str) -> bool);
pub type PortVersionProbe = fn(&str, std::time::Duration) -> flyenv_shared::Result<Option<String>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrewLookup {
    Direct,
    /// Probe the declared tap and the unqualified base formula independently.
    /// This does not opt the module into numbered sibling searches.
    DirectWithTap,
    ExactSearch,
    /// Query only the base and numbered siblings actually returned by search.
    VersionedSearch,
    /// Search multiple declared core families in one request, including @versions.
    VersionedFamilies(&'static [&'static str]),
    Versioned,
    /// The base formula always participates, even before the tap is installed.
    /// Only qualified, numbered siblings from the same tap can be added.
    TappedVersions {
        /// The registered tap command may differ from Homebrew's canonical formula namespace.
        tap_command: &'static str,
    },
    /// Core server formulae with mutually independent versioned siblings.
    IndependentVersions,
    /// Versioned formulae supplied both by Core and an optional declared tap.
    CoreAndTap,
}

/// Optional MacPorts-specific name and filters, supplied by the module.
#[derive(Clone, Copy)]
pub struct PortQuery {
    pub name: &'static str,
    /// A built-in module may declare a broader search and a matching name predicate.
    pub family: Option<PortFamily>,
    pub description: Option<fn(&str) -> bool>,
    /// Space-separated category sequence, or empty to allow any category.
    pub category: &'static str,
    /// Require a numeric suffix with optional dotted components instead of optional digits.
    pub dotted_version: bool,
    /// Do not include numbered sibling ports in the search or result set.
    pub exact: bool,
    /// Some modules use a CLI presence check instead of port's active version.
    pub installed: Option<fn(&str) -> bool>,
    /// Some publishers locate an installation by the catalog release, not by its port name.
    pub installed_release: Option<fn(&str) -> bool>,
    pub supports_version: Option<fn(&str) -> bool>,
    pub install_option: Option<fn(&str) -> Option<&'static str>>,
}

impl From<&'static str> for PortQuery {
    fn from(name: &'static str) -> Self {
        Self {
            name,
            family: None,
            description: None,
            category: "",
            dotted_version: false,
            exact: false,
            installed: None,
            installed_release: None,
            supports_version: None,
            install_option: None,
        }
    }
}

#[derive(Clone, Copy)]
pub struct CatalogSpec {
    pub package: &'static str,
    pub port_package: Option<PortQuery>,
    pub brew_lookup: BrewLookup,
    pub row_actions: bool,
    pub official_brew: Option<OfficialBrew>,
    /// An empty description disables MacPorts for modules with a Homebrew-only catalog.
    pub port_description: &'static str,
    /// Some ports report installation by matching the live executable to the catalog row.
    pub port_version: Option<PortVersionProbe>,
    pub port_companions: Option<fn(&str) -> Vec<String>>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PackageSource {
    Brew,
    Port,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CatalogPart {
    Tap,
    Formulae,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct CatalogQuery {
    pub source: PackageSource,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part: Option<CatalogPart>,
}

impl CatalogSpec {
    pub fn supports(self, source: PackageSource) -> bool {
        source != PackageSource::Port || !self.port_description.is_empty()
    }

    /// Validate before manager discovery or a module's empty-catalog shortcut.
    pub fn validate_part(
        self,
        source: PackageSource,
        part: Option<CatalogPart>,
    ) -> flyenv_shared::Result<()> {
        if part.is_some()
            && (source != PackageSource::Brew
                || !matches!(
                    self.brew_lookup,
                    BrewLookup::TappedVersions { .. } | BrewLookup::DirectWithTap
                ))
        {
            return Err(flyenv_shared::Error::new(
                "unsupported_capability",
                "Independent catalog query is unavailable",
            ));
        }
        Ok(())
    }
}

#[derive(Serialize)]
pub struct PackageManagers {
    pub brew: bool,
    pub port: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageRow {
    pub name: String,
    pub version: String,
    pub installed: Vec<String>,
    pub active: Option<String>,
    pub installation_known: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub trust_required: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub companions: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conflicting_formula: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port_install_option: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CatalogProgram {
    pub path: String,
    pub elevated: bool,
}

#[derive(Debug, Default, Serialize)]
pub struct PackageCatalog {
    #[serde(rename = "missingTap", skip_serializing_if = "Option::is_none")]
    pub missing_tap: Option<String>,
    pub rows: Vec<PackageRow>,
    pub warnings: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program: Option<CatalogProgram>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CatalogChange {
    Tap,
    Install,
    Uninstall,
    Trust,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CatalogTarget {
    pub source: PackageSource,
    pub action: CatalogChange,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manager_path: Option<String>,
    pub name: String,
    pub version: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CatalogOpen {
    pub module: String,
    pub key: String,
    pub target: CatalogTarget,
    pub confirmed: bool,
    pub resume_only: bool,
    pub rows: u32,
    pub cols: u32,
}

/// A second catalog tied to one verified installation. The provider owns
/// membership checks and local file effects, never the PTY command line.
#[cfg(target_os = "macos")]
pub mod related {
    use super::PackageSource;
    use flyenv_shared::Result;
    use std::path::Path;

    pub enum Action {
        Install,
        Upgrade,
        Cleanup,
    }
    pub enum Completed<'a> {
        Homebrew { prefix: &'a Path, cellar: &'a Path },
        MacPorts,
    }
    pub type Completion = Box<dyn FnOnce(Completed<'_>) -> Result<()> + Send>;

    pub struct Change {
        /// Only a module may opt its related installation into whole-tap trust.
        pub brew_install_trust: Option<&'static str>,
        pub check: Box<dyn Fn() -> Result<()> + Send>,
        pub after_success: Option<Completion>,
    }
    #[derive(serde::Deserialize, serde::Serialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    pub struct Removal {
        pub source: PackageSource,
        pub bin: std::path::PathBuf,
        pub manager_path: std::path::PathBuf,
        pub name: String,
        pub revision: String,
        pub confirmed: bool,
    }

    pub trait Provider: Send + Sync {
        fn remove(&self, request: Removal) -> Result<()>;
        fn check_names(&self, bin: &Path, names: &[String]) -> Result<()>;
        fn authorize(
            &self,
            bin: &Path,
            manager: &Path,
            source: PackageSource,
            name: &str,
            action: Action,
        ) -> Result<Change>;
    }
}
