//! The declaration comes from the built-in module, never from a UI command line.
use serde::{Deserialize, Serialize};

pub struct CatalogSpec {
    pub package: &'static str,
    pub brew_versioned: bool,
    pub port_description: &'static str,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PackageSource {
    Brew,
    Port,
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
}

#[derive(Debug, Default, Serialize)]
pub struct PackageCatalog {
    pub rows: Vec<PackageRow>,
    pub warnings: Vec<String>,
}
