//! The declaration comes from the built-in module, never from a UI command line.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy)]
pub struct OfficialBrew {
    pub tap: &'static str,
    pub families: &'static [&'static str],
}

pub type PortVersionProbe = fn(&str, std::time::Duration) -> flyenv_shared::Result<Option<String>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrewLookup {
    Direct,
    ExactSearch,
    Versioned,
}

#[derive(Clone, Copy)]
pub struct CatalogSpec {
    pub package: &'static str,
    pub port_package: Option<&'static str>,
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

impl CatalogSpec {
    pub fn supports(self, source: PackageSource) -> bool {
        source != PackageSource::Port || !self.port_description.is_empty()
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
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub companions: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct CatalogProgram {
    pub path: String,
    pub elevated: bool,
}

#[derive(Debug, Default, Serialize)]
pub struct PackageCatalog {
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
