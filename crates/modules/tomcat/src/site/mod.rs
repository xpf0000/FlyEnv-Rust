//! Tomcat virtual hosts use their own deployment and descriptor semantics.
mod candidates;
mod controller;
mod files;
mod publication;
mod qr;
mod xml;
use publication::Publication;

use super::*;
use flyenv_shared::Error;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub use controller::{Action, Catalog, Change, Position, Registry};
pub(super) use controller::{Repair, operations};
pub type Source = Arc<dyn Registry>;

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Site {
    pub id: u64,
    pub name: String,
    pub root: PathBuf,
    pub port: Ports,
    #[serde(rename = "useSSL")]
    pub use_ssl: bool,
    #[serde(rename = "autoSSL")]
    pub auto_ssl: bool,
    pub ssl: Certificate,
    pub tomcat: Deployments,
    #[serde(rename = "isTop")]
    pub is_top: bool,
    #[serde(rename = "projectPort")]
    pub project_port: Option<u16>,
    pub mark: String,
    pub url: String,
    #[serde(rename = "envFile")]
    pub env_file: String,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct Ports {
    pub tomcat: u16,
    pub tomcat_ssl: u16,
}
impl Default for Ports {
    fn default() -> Self {
        Self {
            tomcat: 80,
            tomcat_ssl: 443,
        }
    }
}

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Certificate {
    pub cert: PathBuf,
    pub key: PathBuf,
}

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Deployments {
    pub contexts: Vec<Context>,
    pub rewrite: Rewrite,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Context {
    pub id: String,
    pub path: String,
    pub doc_base: PathBuf,
}

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Rewrite {
    pub enabled: bool,
    pub content: String,
}

fn invalid(message: &str) -> Error {
    Error::new("tomcatSite", message)
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn xml_path(path: &Path) -> String {
    let value = path.to_string_lossy();
    #[cfg(windows)]
    let value = flyenv_platform::discovery::windows::external_path(&value).replace('\\', "/");
    escape(&value)
}

fn descriptor(path: &str) -> Result<String> {
    if path == "/" {
        return Ok("ROOT.xml".into());
    }
    let tail = path
        .strip_prefix('/')
        .ok_or_else(|| invalid("Expected an absolute Context path"))?;
    if tail.split('/').any(|part| {
        matches!(part, "" | "." | "..")
            || !part
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"._~-".contains(&c))
    }) {
        return Err(invalid("Unsafe Tomcat Context path"));
    }
    Ok(format!("{}.xml", tail.replace('/', "#")))
}

impl Context {
    fn native(&self, root: &Path, require: bool) -> Result<bool> {
        if !self.doc_base.is_absolute() {
            return Err(invalid("Expected an absolute Context docBase"));
        }
        if !require && !self.doc_base.try_exists()? {
            return Ok(false);
        }
        let path = self.doc_base.canonicalize()?;
        let is_dir = path.is_dir();
        if !(is_dir
            || path.is_file()
                && self
                    .doc_base
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("war")))
        {
            return Err(invalid("Context docBase must be a directory or WAR file"));
        }
        let base = if root.try_exists()? {
            root.canonicalize()?
        } else {
            root.to_owned()
        };
        if !path.starts_with(&base) {
            return Ok(false);
        }
        let stem = if is_dir {
            path.file_name()
        } else {
            path.file_stem()
        }
        .and_then(|s| s.to_str())
        .unwrap_or_default();
        let natural = if stem == "ROOT" {
            "/".into()
        } else {
            format!("/{stem}")
        };
        if path.parent() != Some(base.as_path()) || self.path != natural {
            return Err(invalid("Context docBase must be outside appBase"));
        }
        Ok(true)
    }
}

impl Site {
    fn hostname(&self) -> String {
        self.name.trim().to_ascii_lowercase()
    }
    // The edited row must have live paths. Previously registered rows are
    // checked together by prepare(), which may also repair a missing leaf.
    fn validate(&self, edited_against: Option<&[&str]>) -> Result<()> {
        let require = edited_against.is_some();
        let name = self.hostname();
        if name.len() > 253
            || name.split('.').any(|label| {
                label.is_empty()
                    || label.len() > 63
                    || label.starts_with('-')
                    || label.ends_with('-')
                    || !label
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || c == b'-')
            })
        {
            return Err(invalid("Invalid Tomcat hostname"));
        }
        if !self.root.is_absolute() || (require || self.root.try_exists()?) && !self.root.is_dir() {
            return Err(invalid("Expected an absolute Tomcat appBase directory"));
        }
        if self.port.tomcat == 0
            || self.port.tomcat_ssl == 0
            || self.use_ssl && self.port.tomcat == self.port.tomcat_ssl
        {
            return Err(invalid("Invalid Tomcat connector ports"));
        }
        let mut ids = BTreeSet::new();
        let mut paths = BTreeSet::new();
        for context in &self.tomcat.contexts {
            if context.id.is_empty()
                || !context.id.bytes().all(|c| c.is_ascii_alphanumeric())
                || !ids.insert(&context.id)
                || !paths.insert(descriptor(&context.path)?)
            {
                return Err(invalid("Invalid or duplicate Tomcat Context"));
            }
            context.native(&self.root, require)?;
        }
        if edited_against.is_some_and(|others| {
            others
                .iter()
                .any(|candidate| candidate.trim().eq_ignore_ascii_case(&name))
        }) {
            return Err(invalid(&format!(
                "Tomcat hostname already belongs to another Tomcat site: {name}"
            )));
        }
        if require
            && self.use_ssl
            && !self.auto_ssl
            && !(self.ssl.cert.is_file() && self.ssl.key.is_file())
        {
            return Err(invalid("Missing Tomcat certificate or key"));
        }
        Ok(())
    }
}

pub(super) fn prepare(base: &Path, run: &Path, logs: &Path, sites: &[Site]) -> Result<Publication> {
    let mut hosts = BTreeMap::new();
    for site in sites {
        site.validate(None)?;
        if hosts.insert(site.hostname(), site).is_some() {
            return Err(invalid("Duplicate Tomcat hostname"));
        }
    }
    let server = run.join("conf/server.xml");
    let original = std::fs::read_to_string(&server)?;
    let rendered = xml::render(&original, &hosts, logs)?;
    server_xml::listeners(&rendered)?;
    let mut changes = files::prepare(base, run, &hosts)?;
    if original != rendered {
        std::fs::write(server, &rendered)?;
        changes.change(base.join("conf/server.xml"), Some(original), Some(rendered))?;
    }
    Ok(changes)
}

// Keep keys alive for as long as a running or fallback launch can use them.
pub(super) struct RetiredLeaf {
    source: Source,
    site: Site,
}
impl Drop for RetiredLeaf {
    fn drop(&mut self) {
        if let Ok(current) = self.source.read() {
            let _ = self.source.release(&current.revision, &self.site);
        }
    }
}
