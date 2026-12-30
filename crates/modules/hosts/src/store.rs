#[cfg(any(target_os = "macos", windows))]
pub(crate) mod backup;
mod catalog;
mod logs;
#[cfg(any(unix, windows))]
mod release;
#[cfg(any(unix, windows))]
mod tomcat;
#[cfg(any(unix, windows))]
pub use tomcat::TomcatListing;
pub(crate) mod vhost;
use flyenv_core::files;
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
};

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SiteDraft {
    pub name: String,
    pub alias: String,
    pub root: PathBuf,
    pub http_port: u16,
    pub https_port: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apache_port: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apache_https_port: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caddy_port: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caddy_https_port: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frankenphp_port: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frankenphp_https_port: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reverse_proxy: Option<Vec<SiteProxy>>,
    pub use_ssl: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_ssl: Option<bool>,
    pub cert: PathBuf,
    pub key: PathBuf,
    pub php_bin: Option<PathBuf>,
    /// Original FlyEnv minor code, e.g. 83 for PHP 8.3. An explicit zero clears it on save.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub php_version: Option<u32>,
    /// Omission preserves existing data. An empty string clears a known preset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nginx_rewrite: Option<String>,
    /// Stored with host.json. These values do not execute commands or authorize listeners.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<SiteDetails>,
}

#[derive(Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SiteDetails {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bookmark: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub php_version_full: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env_file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_port: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_command: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tomcat_port: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tomcat_https_port: Option<u16>,
}

#[derive(Clone, Deserialize, Serialize, PartialEq)]
pub struct SiteProxy {
    pub path: String,
    pub url: String,
}

#[derive(Serialize)]
pub struct Site {
    pub id: String,
    // Only the park operation can create this state. It is never a request field.
    #[serde(skip)]
    pub(super) parked_without_pair: bool,
    #[serde(rename = "isTop", skip_serializing_if = "std::ops::Not::not")]
    pub is_top: bool,
    #[serde(rename = "legacyReview", skip_serializing_if = "std::ops::Not::not")]
    pub legacy_review: bool,
    #[serde(flatten)]
    pub draft: SiteDraft,
}

#[derive(Serialize)]
pub struct SiteList {
    #[serde(skip)]
    vhosts: Option<vhost::Loaded>,
    #[cfg(any(unix, windows))]
    #[serde(skip)]
    retired_leaf: Option<Box<Site>>,
    pub total: usize,
    #[serde(rename = "otherNames")]
    pub other_names: Vec<String>,
    pub revision: String,
    pub items: Vec<Site>,
    #[serde(rename = "applyError")]
    pub apply_error: Option<String>,
    pub staged: bool,
    // The exact ID selected during this registration, never supplied by a caller.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    #[serde(skip)]
    pub(crate) automatic_leaf: Option<String>,
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    #[serde(rename = "certificateError", skip_serializing_if = "Option::is_none")]
    pub(crate) certificate_error: Option<String>,
    #[cfg(target_os = "linux")]
    #[serde(
        rename = "certificateNeedsHelper",
        skip_serializing_if = "Option::is_none"
    )]
    pub(crate) certificate_needs_helper: Option<bool>,
    #[cfg(windows)]
    #[serde(rename = "certificateRequest", skip_serializing_if = "Option::is_none")]
    pub(crate) certificate_request: Option<String>,
}

#[derive(Serialize)]
pub(super) struct SiteAuthority {
    pub certificate: PathBuf,
    pub fingerprint: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum SiteCertificateTrust {
    #[cfg(target_os = "macos")]
    Missing,
    #[cfg(target_os = "macos")]
    Trusted,
    #[cfg(target_os = "macos")]
    Untrusted,
    #[cfg(not(target_os = "macos"))]
    Unsupported,
}

struct Document {
    path: PathBuf,
    identity: String,
    revision: String,
    exists: bool,
    rows: Vec<Value>,
}

pub struct Sites {
    pub(crate) dns: crate::split_dns::Controller,
    application_root: PathBuf,
    directory: ManagedDirectory,
    edit: Mutex<()>,
    #[cfg(target_os = "macos")]
    rewrite_cache: Mutex<rewrite::Cache>,
}
#[cfg(unix)]
impl Drop for Sites {
    fn drop(&mut self) {
        // A fork can briefly keep the file description alive after its owner closes it.
        if let Some(lease) = std::sync::Arc::get_mut(&mut self.directory.lease) {
            let _ = lease.unlock();
        }
    }
}

#[cfg(any(target_os = "macos", windows))]
pub(crate) mod legacy;
#[cfg(unix)]
mod retired_logs;
#[cfg(target_os = "macos")]
pub(crate) mod rewrite;
#[cfg(unix)]
pub use retired_logs::SiteLogOwner;

pub(super) fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

pub(super) fn valid_name(name: &str) -> bool {
    let host = name.strip_prefix("*.").unwrap_or(name);
    host.len() <= 253
        && host
            .strip_suffix('.')
            .unwrap_or(host)
            .split('.')
            .all(|label| {
                !label.is_empty()
                    && label.len() <= 63
                    && !label.starts_with('-')
                    && !label.ends_with('-')
                    && label
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            })
}

fn id(row: &Value) -> Option<String> {
    let key = &row["id"];
    key.as_str()
        .map(str::to_owned)
        .or_else(|| key.as_u64().map(|value| value.to_string()))
        .filter(|value| valid_id(value))
}
pub(super) fn validate_registry_rows(rows: &[Value]) -> Result<()> {
    let mut ids = BTreeSet::new();
    if rows
        .iter()
        .any(|row| id(row).is_none_or(|key| !ids.insert(key)))
    {
        return Err(Error::new("sites", "Invalid or duplicate site ID"));
    }
    Ok(())
}

fn is_web_site(row: &Value) -> bool {
    matches!(
        row.get("type").and_then(Value::as_str),
        None | Some("" | "php")
    )
}
fn port(row: &Value, name: &str, default: u16) -> u16 {
    row["port"][name]
        .as_u64()
        .and_then(|value| u16::try_from(value).ok())
        .unwrap_or(default)
}
fn optional_port(row: &Value, name: &str) -> Option<u16> {
    row["port"][name]
        .as_u64()
        .and_then(|value| u16::try_from(value).ok())
}

fn path(row: &Value, name: &str) -> PathBuf {
    row[name].as_str().map(PathBuf::from).unwrap_or_default()
}

pub enum SitePhp<'a> {
    Bin(&'a Path),
    LegacyMinor(u32),
}

impl SiteDraft {
    pub fn php_runtime(&self) -> Option<SitePhp<'_>> {
        self.php_bin.as_deref().map(SitePhp::Bin).or_else(|| {
            self.php_version
                .filter(|&code| code > 0)
                .map(SitePhp::LegacyMinor)
        })
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.name.as_str())
            .chain(
                self.alias
                    .split(|c: char| c.is_whitespace() || c == ',' || c == ';'),
            )
            .filter(|alias| !alias.is_empty())
    }

    fn ports(&self) -> [(u16, u16); 4] {
        let pair = |http: Option<u16>, tls: Option<u16>| {
            (
                http.unwrap_or(0),
                if self.use_ssl { tls.unwrap_or(0) } else { 0 },
            )
        };
        [
            pair(Some(self.http_port), Some(self.https_port)),
            pair(self.apache_port, self.apache_https_port),
            pair(
                self.caddy_port.filter(|p| *p >= crate::MIN_WEB_PORT),
                self.caddy_https_port.filter(|p| *p >= crate::MIN_WEB_PORT),
            ),
            pair(
                self.frankenphp_port
                    .or(self.caddy_port)
                    .filter(|p| *p >= crate::MIN_WEB_PORT),
                self.frankenphp_https_port
                    .or(self.caddy_https_port)
                    .filter(|p| *p >= crate::MIN_WEB_PORT),
            ),
        ]
    }

    fn manual_pair_omitted(&self) -> bool {
        self.use_ssl
            && self.auto_ssl != Some(true)
            && (self.https_port != 0 || self.apache_https_port.unwrap_or(0) != 0)
            && self.cert.as_os_str().is_empty()
            && self.key.as_os_str().is_empty()
    }

    fn validate(&mut self, parked: bool) -> Result<()> {
        if let Some(value) = &self.nginx_rewrite
            && !value.is_empty()
            && crate::nginx::preset(value).is_none()
        {
            return Err(Error::new(
                "rewrite",
                "Select a built-in Nginx rewrite preset",
            ));
        }
        self.name = self.name.trim().to_ascii_lowercase();
        self.alias = self.alias.trim().to_ascii_lowercase();
        self.check_site_inputs()?;
        self.root = self.root.canonicalize()?;
        if self.auto_ssl != Some(true) && !(parked && self.manual_pair_omitted()) {
            self.check_certificate_paths()?;
            if self.use_ssl && !self.cert.as_os_str().is_empty() {
                self.cert = self.cert.canonicalize()?;
                self.key = self.key.canonicalize()?;
            }
        }
        Ok(())
    }

    fn check_site_inputs(&self) -> Result<()> {
        self.check_registration()?;
        if !self.root.is_dir() {
            return Err(Error::new("root", "Choose an existing site directory"));
        }
        Ok(())
    }

    pub(super) fn check_registration(&self) -> Result<()> {
        if self.name.starts_with('*')
            || !valid_name(&self.name)
            || self.names().count() > 32
            || self.names().any(|name| !valid_name(name))
        {
            return Err(Error::new("host", "Enter a hostname and valid aliases"));
        }
        if self.http_port == 0
            || (self.use_ssl && self.http_port == self.https_port)
            || (self.use_ssl
                && self.https_port == 0
                && self.apache_https_port.unwrap_or(0) == 0
                && crate::CaddyEngine::Caddy.https_port(self) == 0
                && crate::CaddyEngine::FrankenPhp.https_port(self) == 0)
        {
            return Err(Error::new(
                "port",
                "Enter separate nonzero HTTP and HTTPS ports",
            ));
        }
        if !self.root.is_absolute() {
            return Err(Error::new("root", "Choose an existing site directory"));
        }
        if self.php_bin.as_ref().is_some_and(|bin| !bin.is_absolute()) {
            return Err(Error::new(
                "selection",
                "Select an installed PHP-FPM executable",
            ));
        }
        Ok(())
    }

    fn check_certificate_paths(&self) -> Result<()> {
        if self.use_ssl
            && (self.https_port != 0
                || self.apache_https_port.unwrap_or(0) != 0
                || !self.cert.as_os_str().is_empty()
                || !self.key.as_os_str().is_empty())
        {
            for file in [&self.cert, &self.key] {
                if !file.is_absolute() || !file.is_file() {
                    return Err(Error::new(
                        "certificate",
                        "Select a certificate and private key",
                    ));
                }
            }
        }
        Ok(())
    }

    fn into_row(self, before: Option<&Value>, id: &str) -> Value {
        let pair_omitted = self.manual_pair_omitted();
        let mut row = before.cloned().unwrap_or_else(|| {
            json!({
                "id":id,"type":"php","url":"","envFile":"","autoSSL":false,
                "nginx":{"rewrite":""},
                "port":{"caddy":80,"caddy_ssl":443,"tomcat":8080,"tomcat_ssl":8443},
                "ssl":{}
            })
        });
        row["name"] = json!(self.name);
        row["alias"] = json!(self.alias);
        row["root"] = json!(self.root);
        row["useSSL"] = json!(self.use_ssl);
        if let Some(auto) = self.auto_ssl {
            row["autoSSL"] = json!(auto);
        }
        if let Some(rewrite) = self.nginx_rewrite {
            #[cfg(target_os = "macos")]
            crate::nginx::mark_site_rule(&mut row["nginx"], &rewrite);
            row["nginx"]["rewrite"] = json!(rewrite);
        }
        row["port"]["nginx"] = json!(self.http_port);
        row["port"]["nginx_ssl"] = json!(self.https_port);
        for (name, value) in [
            ("apache", self.apache_port),
            ("apache_ssl", self.apache_https_port),
            ("caddy", self.caddy_port),
            ("caddy_ssl", self.caddy_https_port),
            ("frankenphp", self.frankenphp_port),
            ("frankenphp_ssl", self.frankenphp_https_port),
        ] {
            if let Some(port) = value {
                row["port"][name] = json!(port);
            }
        }
        row["ssl"]["cert"] = json!(self.cert);
        row["ssl"]["key"] = json!(self.key);
        if !pair_omitted && let Some(ssl) = row["ssl"].as_object_mut() {
            ssl.remove("parkedWithoutPair");
        }
        if let Some(proxy) = self.reverse_proxy {
            row["reverseProxy"] = json!(proxy);
        }
        let has_php_version = self
            .details
            .as_ref()
            .is_some_and(|d| d.php_version_full.is_some());
        if let Some(details) = self.details {
            details.apply(&mut row);
        }
        if self.php_bin.is_some() || self.php_version == Some(0) {
            if let Some(fields) = row.as_object_mut() {
                fields.remove("phpVersion");
                if self.php_bin.is_none() || !has_php_version {
                    fields.remove("phpVersionFull");
                }
            }
        } else if let Some(code) = self.php_version {
            row["phpVersion"] = json!(code);
        }
        row["phpBin"] = json!(self.php_bin);
        if let Some(fields) = row.as_object_mut() {
            fields.remove("legacyReview");
            fields.remove("flyenvUnresolvedPhp");
        }
        row
    }
}

impl SiteDetails {
    fn read(row: &Value) -> Option<Self> {
        let string = |name: &str| row[name].as_str().map(str::to_owned);
        let value = Self {
            url: string("url"),
            mark: string("mark"),
            bookmark: string("bookmark"),
            env_file: string("envFile"),
            php_version_full: string("phpVersionFull"),
            project_name: string("projectName"),
            start_command: string("startCommand"),
            project_port: row["projectPort"]
                .as_u64()
                .and_then(|n| u16::try_from(n).ok()),
            tomcat_port: optional_port(row, "tomcat"),
            tomcat_https_port: optional_port(row, "tomcat_ssl"),
        };
        (value != Self::default()).then_some(value)
    }

    fn apply(self, row: &mut Value) {
        for (name, value) in [
            ("url", self.url),
            ("mark", self.mark),
            ("bookmark", self.bookmark),
            ("phpVersionFull", self.php_version_full),
            ("envFile", self.env_file),
            ("projectName", self.project_name),
            ("startCommand", self.start_command),
        ] {
            if let Some(value) = value {
                row[name] = Value::String(value);
            }
        }
        if let Some(port) = self.project_port {
            row["projectPort"] = json!(port);
        }
        if let Some(port) = self.tomcat_port {
            row["port"]["tomcat"] = json!(port);
        }
        if let Some(port) = self.tomcat_https_port {
            row["port"]["tomcat_ssl"] = json!(port);
        }
    }
}

impl Site {
    // Host/index.ts clears both paths on park. Nginx and Apache omit their
    // SSL listener; Caddy and FrankenPHP can still use their internal issuer.
    pub(super) fn use_file_tls(&self) -> bool {
        self.draft.use_ssl && !(self.parked_without_pair && self.draft.manual_pair_omitted())
    }

    // Guard registered paths that actually enter the running document. A
    // hand-written vhost can point elsewhere or serve no files at all.
    pub(super) fn check_render_paths(
        &self,
        source: &str,
        validate: impl Fn(&Path) -> Result<String>,
    ) -> Result<()> {
        let draft = &self.draft;
        draft.check_registration()?;
        for (path, directory) in std::iter::once((&draft.root, true))
            .chain(self.use_file_tls().then_some((&draft.cert, false)))
            .chain(self.use_file_tls().then_some((&draft.key, false)))
        {
            if path.as_os_str().is_empty()
                || !source.contains(&format!("\"{}\"", vhost::path_value(path)))
            {
                continue;
            }
            let matches = if directory {
                path.is_dir()
            } else {
                path.is_file()
            };
            if !matches || path.canonicalize()? != *path {
                return Err(Error::new(
                    "ownership",
                    "The saved site path changed. Select it again.",
                ));
            }
            validate(path)?;
        }
        Ok(())
    }

    fn from_row(row: &Value) -> Option<Self> {
        Some(Self {
            id: id(row)?,
            parked_without_pair: row["ssl"]["parkedWithoutPair"] == true,
            is_top: row["isTop"] == true,
            legacy_review: row["legacyReview"] == true,
            draft: SiteDraft {
                details: SiteDetails::read(row),
                name: row["name"].as_str().unwrap_or_default().to_owned(),
                alias: row["alias"].as_str().unwrap_or_default().to_owned(),
                root: path(row, "root"),
                http_port: port(row, "nginx", 80),
                // Custom legacy snippets remain private in the source document.
                nginx_rewrite: crate::nginx::stored(&row["nginx"]).map(str::to_owned),
                https_port: port(row, "nginx_ssl", 443),
                apache_port: optional_port(row, "apache"),
                apache_https_port: optional_port(row, "apache_ssl"),
                caddy_port: optional_port(row, "caddy"),
                caddy_https_port: optional_port(row, "caddy_ssl"),
                frankenphp_port: optional_port(row, "frankenphp"),
                frankenphp_https_port: optional_port(row, "frankenphp_ssl"),
                reverse_proxy: row
                    .get("reverseProxy")
                    .and_then(|value| serde_json::from_value(value.clone()).ok()),
                use_ssl: row["useSSL"].as_bool().unwrap_or(false),
                auto_ssl: row["autoSSL"].as_bool(),
                cert: path(&row["ssl"], "cert"),
                key: path(&row["ssl"], "key"),
                php_version: row["phpVersion"]
                    .as_u64()
                    .and_then(|code| u32::try_from(code).ok())
                    .filter(|&code| code > 0),
                php_bin: row["phpBin"]
                    .as_str()
                    .filter(|value| !value.is_empty())
                    .map(PathBuf::from),
            },
        })
    }
}

impl Document {
    fn revision(&self) -> Option<&str> {
        self.exists.then_some(self.revision.as_str())
    }

    fn list(&self) -> SiteList {
        SiteList {
            vhosts: None,
            #[cfg(any(unix, windows))]
            retired_leaf: None,
            total: self.rows.len(),
            other_names: self
                .rows
                .iter()
                .filter(|row| !is_web_site(row) && row["legacyReview"] != true)
                .filter_map(|row| row["name"].as_str().map(str::to_owned))
                .collect(),
            revision: self.revision.clone(),
            apply_error: None,
            staged: false,
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            automatic_leaf: None,
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            certificate_error: None,
            #[cfg(target_os = "linux")]
            certificate_needs_helper: None,
            #[cfg(windows)]
            certificate_request: None,
            items: self
                .rows
                .iter()
                .filter(|row| is_web_site(row))
                .filter_map(Site::from_row)
                .collect(),
        }
    }

    fn position(&self, key: &str) -> Result<usize> {
        self.rows
            .iter()
            .position(|row| is_web_site(row) && id(row).as_deref() == Some(key))
            .ok_or_else(|| Error::new("missing", "Site registration no longer exists"))
    }
}

impl Sites {
    pub fn open(root: &Path) -> Result<Self> {
        let directory = ManagedDirectory::open(root, "hosts")?;
        directory.mark_initialized()?;
        let application_root = directory
            .path
            .parent()
            .ok_or_else(|| Error::new("path", "Missing site directory parent"))?
            .to_owned();
        Ok(Self {
            application_root,
            dns: Default::default(),
            directory,
            edit: Default::default(),
            #[cfg(target_os = "macos")]
            rewrite_cache: Default::default(),
        })
    }

    pub(super) fn application_root(&self) -> &Path {
        &self.application_root
    }

    fn read(&self) -> Result<Document> {
        self.read_with_creation(true)
    }

    fn read_for_preview(&self) -> Result<Document> {
        self.read_with_creation(false)
    }

    fn read_with_creation(&self, create: bool) -> Result<Document> {
        let root = &self.directory.path;
        if root.canonicalize()? != *root {
            return Err(Error::new("ownership", root.display()));
        }
        let path = crate::registry_path(&self.application_root)?;
        let exists = match path.symlink_metadata() {
            Ok(_) => true,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
            Err(error) => return Err(error.into()),
        };
        if !exists && path.parent() != Some(root.as_path()) {
            return Err(Error::new(
                "conflict",
                "The original site registry was removed",
            ));
        }
        if !exists && !create {
            return Ok(Document {
                path,
                identity: String::new(),
                revision: "missing".into(),
                exists: false,
                rows: Vec::new(),
            });
        }
        if !exists {
            let mut file = tempfile::NamedTempFile::new_in(root)?;
            file.write_all(b"[]")?;
            file.as_file().sync_all()?;
            file.persist_noclobber(&path).map_err(|error| error.error)?;
        }
        let identity = files::file_id(&path.symlink_metadata()?)?;
        let (revision, rows) = crate::read_registry(&self.application_root)?;
        if files::file_id(&path.symlink_metadata()?)? != identity {
            return Err(Error::new(
                "conflict",
                "Site registration changed while reading",
            ));
        }
        crate::registry::pin(&self.application_root)?;
        Ok(Document {
            path,
            identity,
            revision,
            exists: true,
            rows,
        })
    }

    pub(super) fn hosts_entries(&self) -> Result<String> {
        self.hosts_entries_with_creation(true)
    }

    pub(super) fn preview_entries(&self) -> Result<String> {
        self.hosts_entries_with_creation(false)
    }

    fn hosts_entries_with_creation(&self, create: bool) -> Result<String> {
        let families = crate::split_dns::manual_ipv6(self)?;
        let _guard = lock(&self.edit)?;
        let rows = self.read_with_creation(create)?.rows;
        let entries = crate::system_hosts::entries(&rows)?;
        let Some(ipv6) = families else {
            return Ok(entries);
        };
        // Keep the Helper's canonical order, exclusion rules and address families.
        let mut output = Vec::new();
        for name in registration_names(&rows) {
            if name.starts_with("*.")
                || name == "localhost"
                || name.ends_with(".localhost")
                || name.parse::<std::net::IpAddr>().is_ok()
            {
                continue;
            }
            output.push(format!("127.0.0.1     {name}"));
            if ipv6 {
                output.push(format!("::1     {name}"));
            }
        }
        Ok(output.join("\n"))
    }

    pub(super) fn registration_rows(&self) -> Result<Vec<Value>> {
        let _guard = lock(&self.edit)?;
        Ok(self.read_for_preview()?.rows)
    }

    pub(super) fn dns_names(&self) -> Result<BTreeSet<String>> {
        Ok(registration_names(&self.registration_rows()?))
    }

    /// Include read-only project rows when deciding whether this was the first site.
    pub fn only_site_at(&self, revision: &str) -> Result<bool> {
        let _guard = lock(&self.edit)?;
        let doc = self.read_for_preview()?;
        Ok(doc.revision() == Some(revision) && doc.rows.len() == 1 && is_web_site(&doc.rows[0]))
    }

    pub fn list(&self) -> Result<SiteList> {
        let _guard = lock(&self.edit)?;
        Ok(self.read()?.list())
    }

    fn update(
        &self,
        revision: Option<&str>,
        change: impl FnOnce(&mut Document) -> Result<()>,
    ) -> Result<SiteList> {
        self.update_documents(revision, |doc, _| change(doc))
    }

    fn update_documents(
        &self,
        revision: Option<&str>,
        change: impl FnOnce(&mut Document, &mut vhost::Batch<'_>) -> Result<()>,
    ) -> Result<SiteList> {
        let _guard = lock(&self.edit)?;
        let mut doc = self.read_for_preview()?;
        if doc.revision() != revision {
            return Err(Error::new(
                "conflict",
                "Sites changed. Reload before saving.",
            ));
        }
        let mut documents = vhost::Batch::new(self);
        let result = (|| -> Result<()> {
            change(&mut doc, &mut documents)?;
            let text = serde_json::to_string_pretty(&doc.rows)
                .map_err(|error| Error::new("sites", error))?;
            if let Some(revision) = revision {
                let path = crate::registry_path(&self.application_root)?;
                if path != doc.path {
                    return Err(Error::new("conflict", "Site registry changed"));
                }
                let parent = path
                    .parent()
                    .ok_or_else(|| Error::new("path", "Missing site directory"))?;
                let save = if parent == self.directory.path {
                    files::save_private_config_bound
                } else {
                    files::save_confidential_config_bound
                };
                documents.check()?;
                doc.revision = save(&path, parent, &text, revision, &doc.identity)?.revision;
            } else {
                if text.len() as u64 > files::MAX_CONFIG {
                    return Err(Error::new("size", "Configuration exceeds 8 MiB"));
                }
                let revision = format!("{:x}", Sha256::digest(text.as_bytes()));
                let mut file = tempfile::NamedTempFile::new_in(&self.directory.path)?;
                file.write_all(text.as_bytes())?;
                file.as_file().sync_all()?;
                if self.directory.path.canonicalize()? != self.directory.path {
                    return Err(Error::new("ownership", self.directory.path.display()));
                }
                file.persist_noclobber(&doc.path)
                    .map_err(|error| Error::new("conflict", error.error))?;
                doc.revision = revision;
            }
            Ok(())
        })();
        if let Err(mut error) = result {
            documents.rollback(&mut error);
            return Err(error);
        }
        let mut list = doc.list();
        if let Err(error) = documents.commit() {
            list.apply_error = Some(error.message);
        }
        Ok(list)
    }

    pub fn list_with_cleanup_status(&self) -> Result<SiteList> {
        #[cfg(not(unix))]
        return self.list();
        #[cfg(unix)]
        {
            let mut list = self.list()?;
            let mut pending = Vec::new();
            for owner in SiteLogOwner::ALL {
                let label = owner.label();
                match self.pending_log_removals(owner) {
                    Ok(ids) if ids.is_empty() => (),
                    Ok(_) => pending.push(format!(
                        "{label} site log removal is pending. Apply to retry."
                    )),
                    Err(error) => {
                        pending.push(format!("{label} site log removal: {}", error.message))
                    }
                }
            }
            list.apply_error = (!pending.is_empty()).then(|| pending.join("\n"));
            Ok(list)
        }
    }

    pub(super) fn site_authority(&self) -> Result<Option<SiteAuthority>> {
        let _guard = lock(&self.edit)?;
        #[cfg(any(unix, windows))]
        return crate::certificates::authority(&self.directory);
        #[cfg(not(any(unix, windows)))]
        Ok(None)
    }

    #[cfg(any(test, windows))]
    pub(crate) fn registered_authority(
        &self,
        revision: &str,
        id: &str,
    ) -> Result<Option<crate::certificates::registered::Authority>> {
        self.registered_for(revision, id, crate::certificates::LeafProfile::Web)
    }

    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub(crate) fn registered_for(
        &self,
        revision: &str,
        id: &str,
        profile: crate::certificates::LeafProfile,
    ) -> Result<Option<crate::certificates::registered::Authority>> {
        let _guard = lock(&self.edit)?;
        let doc = self.read_for_preview()?;
        if doc.revision() != Some(revision)
            || !valid_id(id)
            || doc.ambiguous_vhost_ids().contains(&id.to_ascii_lowercase())
        {
            return Err(Error::new(
                "conflict",
                "Sites changed. Reload before checking the certificate.",
            ));
        }
        use crate::certificates::LeafProfile;
        let row = match profile {
            LeafProfile::Web => &doc.rows[doc.position(id)?],
            LeafProfile::Tomcat => doc
                .rows
                .iter()
                .find(|row| {
                    row["type"] == "tomcat"
                        && row["id"].as_u64().is_some_and(|key| key.to_string() == id)
                        && row.get("legacyReview").is_none_or(|v| v == false)
                })
                .ok_or_else(|| Error::new("missing", "Tomcat registration no longer exists"))?,
            #[cfg(all(test, target_os = "macos"))]
            LeafProfile::Legacy => return Ok(None),
        };
        let mut site = Site::from_row(row)
            .ok_or_else(|| Error::new("missing", "Site registration no longer exists"))?;
        if profile == LeafProfile::Tomcat {
            // Tomcat owns one SNI host. Its issuer never signs the preserved
            // legacy aliases used by the general Web editor.
            site.draft.name = site.draft.name.trim().to_ascii_lowercase();
            site.draft.alias.clear();
        }
        crate::certificates::registered::check(&self.directory, &site)
    }

    pub(super) fn site_certificate_trust(&self) -> Result<SiteCertificateTrust> {
        #[cfg(target_os = "macos")]
        {
            let _guard = lock(&self.edit)?;
            crate::certificates::macos::system_trust(&self.directory)
        }
        #[cfg(not(target_os = "macos"))]
        Ok(SiteCertificateTrust::Unsupported)
    }

    #[cfg(target_os = "macos")]
    pub(super) fn site_certificate_status(&self) -> Result<crate::certificates::macos::Status> {
        let _guard = lock(&self.edit)?;
        crate::certificates::macos::inspect(&self.directory)
    }

    pub fn save(&self, revision: &str, key: Option<&str>, draft: SiteDraft) -> Result<SiteList> {
        self.save_with_entitlement(revision, key, draft, || Ok(false), false)
    }

    pub(super) fn save_with_entitlement(
        &self,
        revision: &str,
        key: Option<&str>,
        draft: SiteDraft,
        entitled: impl FnOnce() -> Result<bool>,
        park: bool,
    ) -> Result<SiteList> {
        self.save_from_editor(revision, key, draft, entitled, park, None)
    }

    pub(super) fn save_from_editor(
        &self,
        revision: &str,
        key: Option<&str>,
        mut draft: SiteDraft,
        entitled: impl FnOnce() -> Result<bool>,
        park: bool,
        rewrite_stamp: Option<&str>,
    ) -> Result<SiteList> {
        #[cfg(not(target_os = "macos"))]
        let _ = rewrite_stamp;
        #[cfg(any(unix, windows))]
        let mut certificates = IssuedCertificates::default();
        #[cfg(any(unix, windows))]
        let mut retired = None;
        #[cfg(target_os = "macos")]
        let mut exchange = None;
        let saved = self.update_documents(Some(revision), |doc, documents| {
            let position = key.map(|id| doc.position(id)).transpose()?;
            // Requests from earlier clients omit engine-specific fields. Keep their
            // saved values, including the missing field used for legacy fallback.
            let previous = position.map(|index| &doc.rows[index]);
            for (name, requested) in [
                ("apache", &mut draft.apache_port),
                ("apache_ssl", &mut draft.apache_https_port),
                ("caddy", &mut draft.caddy_port),
                ("caddy_ssl", &mut draft.caddy_https_port),
                ("frankenphp", &mut draft.frankenphp_port),
                ("frankenphp_ssl", &mut draft.frankenphp_https_port),
            ] {
                let previous_port = previous.and_then(|row| optional_port(row, name));
                if requested.is_some_and(|port| (1..crate::MIN_WEB_PORT).contains(&port))
                    && *requested != previous_port
                {
                    return Err(Error::new(
                        "port",
                        format!("Choose an unprivileged {name} port (1024–65535)"),
                    ));
                }
                *requested = requested.or(previous_port);
            }
            // into_row has always persisted these defaults for old clients
            // that omit Caddy on creation. They are real listeners on Linux,
            // so #700 must see them before committing the registration.
            #[cfg(target_os = "linux")]
            if previous.is_none() {
                draft.caddy_port.get_or_insert(80);
                draft.caddy_https_port.get_or_insert(443);
            }
            draft.auto_ssl = draft
                .auto_ssl
                .or_else(|| previous.and_then(|row| row["autoSSL"].as_bool()));
            if let Some(before) = previous {
                if draft.nginx_rewrite.is_some() {
                    let nginx = &before["nginx"];
                    let rewrite = &nginx["rewrite"];
                    if (!nginx.is_null() && !nginx.is_object())
                        || (!rewrite.is_null()
                            && !rewrite.as_str().is_some_and(|value| {
                                value.is_empty() || crate::nginx::stored(nginx).is_some()
                            }))
                    {
                        return Err(Error::new(
                            "conflict",
                            "Preserve the site's custom Nginx configuration",
                        ));
                    }
                }
                for field in ["port", "ssl"] {
                    if before
                        .get(field)
                        .is_some_and(|value| !value.is_null() && !value.is_object())
                    {
                        return Err(Error::new("sites", format!("Invalid site {field} data")));
                    }
                }
            }
            let parked = previous
                .filter(|row| {
                    row["ssl"]["parkedWithoutPair"] == true && row["legacyReview"] != true
                })
                .and_then(Site::from_row)
                .is_some_and(|site| site.draft.manual_pair_omitted());
            draft.validate(parked)?;
            let rebuild = previous
                .is_none_or(|row| row["useSSL"].as_bool().unwrap_or(false) != draft.use_ssl);
            // An older client may omit a stored rewrite. Preserve that value,
            // including custom legacy text that is not a runnable preset.
            let may_detect = draft.nginx_rewrite.is_some()
                || previous.is_none_or(|row| {
                    let nginx = &row["nginx"];
                    nginx.is_null()
                        || (nginx.is_object()
                            && (nginx["rewrite"].is_null()
                                || nginx["rewrite"]
                                    .as_str()
                                    .is_some_and(|v| v.trim().is_empty())))
                });
            if rebuild && may_detect {
                crate::nginx::detect_rewrite(&mut draft, false)?;
            }
            #[cfg(any(unix, windows))]
            {
                retired = previous.and_then(Site::from_row);
            }
            let requested = draft.ports();
            if requested.iter().any(|(http, tls)| *http > 0 && http == tls) {
                return Err(Error::new(
                    "port",
                    "A Web server's HTTP and HTTPS ports must differ",
                ));
            }
            let names: BTreeSet<_> = draft.names().map(str::to_owned).collect();
            let sites = doc.list();
            let occupied = sites.items.iter().any(|row| {
                if row.legacy_review || key == Some(&row.id) {
                    return false;
                }
                let same_name = row.draft.names().any(|alias| names.contains(alias));
                requested.iter().zip(row.draft.ports()).any(
                    |(&(http, tls), (other_http, other_tls))| {
                        let mixed =
                            (http > 0 && http == other_tls) || (tls > 0 && tls == other_http);
                        let shared =
                            (http > 0 && http == other_http) || (tls > 0 && tls == other_tls);
                        mixed || (shared && same_name)
                    },
                )
            });
            if occupied {
                return Err(Error::new(
                    "conflict",
                    "The requested ports conflict with an existing hostname or site protocol",
                ));
            }
            let children = if park {
                self.subdomains(&draft, &doc.rows)?
            } else {
                Vec::new()
            };
            let additions = children.len() + usize::from(position.is_none());
            if additions > 0 && doc.rows.len() + additions > 3 && !entitled()? {
                return Err(Error::new("limit", "The free edition supports three sites"));
            }
            let identity = if let Some(key) = key {
                key.to_owned()
            } else {
                new_site_id()?
            };
            if draft.use_ssl && draft.auto_ssl == Some(true) {
                #[cfg(not(any(unix, windows)))]
                return Err(Error::new(
                    "platform",
                    "Automatic site certificates require Unix or Windows",
                ));
                #[cfg(any(unix, windows))]
                {
                    let previous = sites
                        .items
                        .iter()
                        .find(|row| {
                            !row.legacy_review
                                && row.id == identity
                                && row.draft.auto_ssl == Some(true)
                        })
                        .map(|row| &row.draft);
                    self.issue_certificate(
                        &mut draft,
                        &identity,
                        names,
                        previous,
                        &mut certificates,
                    )?;
                }
            }
            if let Some(index) = position {
                #[cfg(target_os = "macos")]
                if let Some(next) = &draft.nginx_rewrite {
                    exchange = Some((
                        previous
                            .and_then(|row| crate::nginx::stored(&row["nginx"]))
                            .unwrap_or_default(),
                        next.clone(),
                    ));
                }
                let row = draft.into_row(previous, &identity);
                #[cfg(target_os = "macos")]
                let row = if exchange.is_some() {
                    self.remember_rewrite(doc, &identity, row, rewrite_stamp)
                } else {
                    row
                };
                if !doc
                    .ambiguous_vhost_ids()
                    .contains(&identity.to_ascii_lowercase())
                {
                    documents.registration(doc, previous, &row)?;
                }
                doc.rows[index] = row;
            } else {
                let first_regular = doc
                    .rows
                    .iter()
                    .position(|row| row["isTop"] != true)
                    .unwrap_or(doc.rows.len());
                let row = draft.into_row(None, &identity);
                documents.registration(doc, None, &row)?;
                doc.rows.insert(first_regular, row);
            }
            let mut rows = Vec::with_capacity(children.len());
            for mut child in children {
                let id = new_site_id()?;
                #[cfg(any(unix, windows))]
                if child.use_ssl && child.auto_ssl == Some(true) {
                    let names = child.names().map(str::to_owned).collect::<BTreeSet<_>>();
                    self.issue_certificate(&mut child, &id, names, None, &mut certificates)?;
                }
                let omitted = child.manual_pair_omitted();
                let mut row = child.into_row(None, &id);
                if omitted {
                    row["ssl"]["parkedWithoutPair"] = json!(true);
                }
                documents.registration(doc, None, &row)?;
                rows.push(row);
            }
            doc.rows.splice(0..0, rows);
            Ok(())
        });
        #[cfg(any(unix, windows))]
        if saved.is_ok() {
            for dir in certificates.staged {
                let _ = dir.keep();
            }
        }
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        let saved = saved.map(|mut list| {
            list.automatic_leaf = certificates.automatic_leaf;
            list
        });
        #[cfg(target_os = "macos")]
        if let (Some(key), Some((before, next)), Ok(list)) = (key, exchange, &saved)
            && let Err(err) =
                self.refresh_open_rewrite(key, before, &next, &list.revision, rewrite_stamp)
        {
            eprintln!("Could not update the open rewrite file ({})", err.code);
        }
        #[cfg(any(unix, windows))]
        let mut saved = saved;
        #[cfg(any(unix, windows))]
        if let (Ok(list), Some(site)) = (&mut saved, retired)
            && let Some(next) = list.items.iter().find(|next| next.id == site.id)
            && (next.draft.use_ssl != site.draft.use_ssl
                || (next.draft.auto_ssl == Some(true) && next.draft.cert != site.draft.cert))
        {
            // Re-signing and SSL rebuilds retire the old owned generation.
            // It may still be referenced by the updated or a sibling row.
            list.retired_leaf = Some(Box::new(site));
        }
        saved
    }

    pub fn remove(&self, revision: &str, key: &str) -> Result<SiteList> {
        #[cfg(unix)]
        let mut rewrite = None;
        #[cfg(any(unix, windows))]
        let mut retired = None;
        #[allow(unused_mut)]
        let mut saved = self.update_documents(Some(revision), |doc, _documents| {
            let index = doc.position(key)?;
            #[cfg(target_os = "macos")]
            _documents.remove(doc, &doc.rows[index])?;
            #[cfg(unix)]
            {
                let nginx = &doc.rows[index]["nginx"];
                rewrite = crate::nginx::stored(nginx).or_else(|| {
                    (nginx["rewrite"].is_null() || nginx["rewrite"] == "").then_some("")
                });
            }
            #[cfg(unix)]
            for owner in SiteLogOwner::ALL {
                let root = self.application_root().join(owner.directory());
                if matches!(owner, SiteLogOwner::Apache)
                    || root.is_symlink()
                    || root.try_exists()?
                {
                    self.mark_log_removal(owner, key)?;
                }
            }
            #[cfg(any(unix, windows))]
            {
                retired = Site::from_row(&doc.rows[index]);
            }
            doc.rows.remove(index);
            Ok(())
        })?;
        #[cfg(unix)]
        if let Err(e) = self.remove_vhosts(key, rewrite) {
            saved.apply_error = Some(e.message);
        }
        #[cfg(any(unix, windows))]
        if saved.apply_error.is_none()
            && let Some(site) = retired
        {
            saved.retired_leaf = Some(Box::new(site));
        }
        Ok(saved)
    }
}

#[cfg(all(test, unix))]
mod lease_tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn final_sites_owner_releases_its_lock_while_a_duplicated_descriptor_is_open() {
        let home = tempfile::tempdir().unwrap();
        let sites = Sites::open(home.path()).unwrap();
        // dup and fork both inherit the open file description holding flock.
        let inherited_fd = sites.directory.lease.try_clone().unwrap();
        let (released, ready) = std::sync::mpsc::channel();
        std::thread::scope(|scope| {
            let home = home.path();
            let waiting = scope.spawn(move || {
                ready.recv().unwrap();
                let reopened = Sites::open(home);
                drop(inherited_fd);
                reopened.unwrap();
            });
            drop(sites);
            released.send(()).unwrap();
            waiting.join().unwrap();
        });
    }

    #[test]
    fn another_lease_owner_retains_the_lock_after_sites_drops() {
        let home = tempfile::tempdir().unwrap();
        let sites = Sites::open(home.path()).unwrap();
        let owner = Arc::clone(&sites.directory.lease);
        drop(sites);
        assert_eq!(Sites::open(home.path()).err().unwrap().code, "inUse");
        drop(owner);
        Sites::open(home.path()).unwrap();
    }
}

pub(super) fn registration_names(rows: &[Value]) -> BTreeSet<String> {
    rows.iter()
        .filter(|row| row["legacyReview"] != true)
        .flat_map(|row| {
            row["name"].as_str().into_iter().chain(
                row["alias"]
                    .as_str()
                    .unwrap_or_default()
                    .split(|c: char| c.is_whitespace() || c == ',' || c == ';'),
            )
        })
        .filter(|name| !name.is_empty())
        .map(|name| name.trim_end_matches('.').to_ascii_lowercase())
        .collect()
}

fn new_site_id() -> Result<String> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|error| Error::new("random", error))?;
    Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
}

#[cfg(any(unix, windows))]
#[derive(Default)]
struct IssuedCertificates {
    staged: Vec<tempfile::TempDir>,
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    automatic_leaf: Option<String>,
}

impl Sites {
    #[cfg(any(unix, windows))]
    fn issue_certificate(
        &self,
        draft: &mut SiteDraft,
        id: &str,
        names: BTreeSet<String>,
        previous: Option<&SiteDraft>,
        certificates: &mut IssuedCertificates,
    ) -> Result<()> {
        let leaf = crate::certificates::leaf(
            &self.directory,
            id,
            &names.into_iter().collect::<Vec<_>>(),
            previous,
            crate::certificates::LeafProfile::Web,
        )?;
        draft.cert = leaf.certificate;
        draft.key = leaf.key;
        draft.check_certificate_paths()?;
        // A single managed leaf identifies the root for the whole submission.
        // Only an issuance triggers a trust lookup. Editing a reused pair
        // must not reopen the authorization dialog after an earlier decline.
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        if leaf.staged.is_some()
            && certificates.automatic_leaf.is_none()
            && crate::certificates::registered::assigned_directory(&self.directory, id, draft)
                .is_some()
        {
            certificates.automatic_leaf = Some(id.to_owned());
        }
        certificates.staged.extend(leaf.staged);
        Ok(())
    }

    // Host/index.ts doPark: one level, prefix each alias, never replace an
    // existing child. Publish the whole registration before refreshing DNS.
    fn subdomains(&self, parent: &SiteDraft, rows: &[Value]) -> Result<Vec<SiteDraft>> {
        let mut names: BTreeSet<_> = rows
            .iter()
            .filter_map(|v| v["name"].as_str())
            .map(str::to_ascii_lowercase)
            .collect();
        let mut directories =
            std::fs::read_dir(&parent.root)?.collect::<std::io::Result<Vec<_>>>()?;
        directories.sort_by_key(|entry| entry.file_name());
        let mut children = Vec::new();
        for entry in directories {
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let Ok(label) = entry.file_name().into_string() else {
                continue;
            };
            let label = label.to_ascii_lowercase();
            let name = format!("{label}.{}", parent.name);
            if !names.insert(name.clone()) {
                continue;
            }
            let mut child = parent.clone();
            child.name = name;
            child.alias = parent
                .names()
                .skip(1)
                .map(|alias| format!("{label}.{alias}"))
                .collect::<Vec<_>>()
                .join("\n");
            child.root = entry.path();
            child.nginx_rewrite = Some(String::new());
            child.cert.clear();
            child.key.clear();
            if child.check_registration().is_err() {
                continue;
            }
            child.validate(true)?;
            if child.root.parent() != Some(&parent.root) || child.root != entry.path() {
                return Err(Error::new("root", "The subdirectory changed while saving"));
            }
            crate::nginx::detect_rewrite(&mut child, true)?;
            children.push(child);
        }
        Ok(children)
    }
}
