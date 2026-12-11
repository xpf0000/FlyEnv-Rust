//! Provenanced TLS inputs from the private Site registry, before generation staging.
use std::path::PathBuf;

pub struct SiteTls {
    pub id: String,
    pub name: String,
    pub names: Vec<String>,
    pub port: u16,
    pub credentials: Option<(PathBuf, PathBuf)>,
}
