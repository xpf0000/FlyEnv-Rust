//! Provenanced inputs from the private Site registry, before generation staging.
use std::path::PathBuf;

pub struct SiteTls {
    pub id: String,
    pub name: String,
    pub names: Vec<String>,
    pub port: u16,
    pub credentials: Option<(PathBuf, PathBuf)>,
}

/// Private Nginx include and legacy PHP fragments requested by the same site snapshot.
#[derive(Default)]
pub struct NginxSiteText {
    pub include: String,
    #[cfg(target_os = "macos")]
    pub php_versions: Vec<u32>,
}
