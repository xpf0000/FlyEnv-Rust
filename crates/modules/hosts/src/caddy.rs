//! Site registration adapts to Caddy and FrankenPHP's separate private owners.
use crate::SiteList;
use flyenv_module_api::sites::SiteTls;
use flyenv_shared::{Error, Result};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CaddyEngine {
    Caddy,
    FrankenPhp,
}

impl CaddyEngine {
    #[cfg(unix)]
    pub fn log_owner(self) -> crate::SiteLogOwner {
        match self {
            Self::Caddy => crate::SiteLogOwner::Caddy,
            Self::FrankenPhp => crate::SiteLogOwner::FrankenPhp,
        }
    }

    pub fn http_port(self, draft: &crate::SiteDraft) -> u16 {
        match self {
            Self::Caddy => draft.caddy_port,
            Self::FrankenPhp => draft.frankenphp_port.or(draft.caddy_port),
        }
        .unwrap_or(0)
    }

    pub fn https_port(self, draft: &crate::SiteDraft) -> u16 {
        if !draft.use_ssl {
            return 0;
        }
        match self {
            Self::Caddy => draft.caddy_https_port,
            Self::FrankenPhp => draft.frankenphp_https_port.or(draft.caddy_https_port),
        }
        .unwrap_or(0)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Caddy => "Caddy",
            Self::FrankenPhp => "FrankenPHP",
        }
    }
}

#[derive(Default)]
pub struct CaddyHosts {
    pub content: String,
    /// Stable site ID to the HTTP hostname and port rendered for this engine.
    pub http_bindings: BTreeMap<String, (String, u16)>,
    pub tls: Vec<SiteTls>,
    pub warnings: Vec<String>,
}

fn quote(value: &str) -> Result<String> {
    if value.is_empty() || value.contains(['{', '}', '\\']) || value.chars().any(char::is_control) {
        return Err(Error::new("siteConfig", "Unsupported Caddy site value"));
    }
    Ok(format!("\"{}\"", value.replace('"', "\\\"")))
}

fn path(value: &Path) -> Result<String> {
    let value = value
        .to_str()
        .ok_or_else(|| Error::new("siteConfig", "Expected a UTF-8 Caddy path"))?;
    quote(value)
}

fn matcher(value: &str) -> Result<String> {
    if !value.starts_with('/') || value.contains(['?', '#']) {
        return Err(Error::new(
            "proxy",
            "Enter an absolute request path for the reverse proxy",
        ));
    }
    quote(value)
}

fn upstream(value: &str) -> Result<String> {
    let authority = value
        .strip_prefix("http://")
        .or_else(|| value.strip_prefix("https://"))
        .unwrap_or(value)
        .trim_end_matches('/');
    if authority.is_empty()
        || !authority.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b':' | b'[' | b']' | b'-')
        })
    {
        return Err(Error::new(
            "proxy",
            "Enter an HTTP or HTTPS upstream address without a path or credentials",
        ));
    }
    quote(value.trim_end_matches('/'))
}

pub fn render_caddy(
    list: &SiteList,
    engine: CaddyEngine,
    logs: &Path,
    socket_for: impl Fn(crate::SitePhp<'_>) -> Result<PathBuf>,
) -> Result<CaddyHosts> {
    let mut out = CaddyHosts::default();
    for site in list.items.iter().filter(|site| !site.legacy_review) {
        let draft = &site.draft;
        let http = engine.http_port(draft);
        let https = engine.https_port(draft);
        if http < 1024 && https < 1024 {
            continue;
        }
        draft.check_render_paths()?;
        if draft.root.canonicalize()? != draft.root {
            return Err(Error::new(
                "ownership",
                "The saved Caddy site directory changed",
            ));
        }
        if !crate::store::valid_id(&site.id) {
            return Err(Error::new("siteConfig", "Invalid site identity"));
        }
        let names: Vec<_> = draft
            .names()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(str::to_owned)
            .collect();
        let root = path(&draft.root)?;
        let file = path(&logs.join(format!("{}.log", site.id)))?;
        let mut body = String::new();
        writeln!(body, " bind 127.0.0.1\n root * {root}").unwrap();
        let compression = if engine == CaddyEngine::FrankenPhp {
            "zstd br gzip"
        } else {
            "zstd gzip"
        };
        writeln!(body, " encode {compression}\n log {{\n  output file {file} {{\n   roll_size 100mb\n   roll_keep 5\n   roll_keep_for 720h\n  }}\n }}").unwrap();
        body.push_str(" route {\n");
        body.push_str("  @hidden path /.git /.git/* /.svn /.svn/* /.user.ini /.htaccess\n  respond @hidden 404\n");
        let proxies = draft.reverse_proxy.as_deref().unwrap_or_default();
        if proxies.len() > 64 {
            return Err(Error::new(
                "proxy",
                "A site can use up to 64 reverse proxy rules",
            ));
        }
        for proxy in proxies {
            let matcher = matcher(&proxy.path)?;
            let upstream = upstream(proxy.url.trim())?;
            writeln!(body, "  reverse_proxy {matcher} {upstream} {{\n   header_up X-Real-IP {{remote}}\n   header_up X-Forwarded-For {{remote}}\n   header_up X-Forwarded-Proto {{scheme}}\n  }}").unwrap();
        }
        if engine == CaddyEngine::FrankenPhp {
            body.push_str("  php_server\n");
        } else {
            if let Some(bin) = draft.php_runtime() {
                let socket = socket_for(bin)?;
                let socket = socket
                    .to_str()
                    .ok_or_else(|| Error::new("siteConfig", "Expected a UTF-8 PHP socket path"))?;
                writeln!(body, "  php_fastcgi {}", quote(&format!("unix/{socket}"))?).unwrap();
            }
            // If FastCGI is disabled, keep PHP sources out of static responses.
            body.push_str("  @php path *.php *.phtml *.phar\n  respond @php 404\n  file_server\n");
        }
        body.push_str(" }\n");
        for (port, secure) in [(http, false), (https, true)] {
            if port < 1024 {
                if port > 0 {
                    out.warnings.push(format!(
                        "{}: binding {} port {port} needs separate authorization",
                        draft.name,
                        engine.label()
                    ));
                }
                continue;
            }
            let scheme = if secure { "https" } else { "http" };
            let authorities = names
                .iter()
                .map(|host| format!("{scheme}://{host}:{port}"))
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(out.content, "\n{authorities} {{").unwrap();
            if secure {
                let credentials =
                    if draft.cert.as_os_str().is_empty() && draft.key.as_os_str().is_empty() {
                        out.content.push_str(" tls internal\n");
                        None
                    } else {
                        writeln!(
                            out.content,
                            " tls \"__flyenv_cert_{}__\" \"__flyenv_key_{}__\"",
                            site.id, site.id
                        )
                        .unwrap();
                        Some((draft.cert.clone(), draft.key.clone()))
                    };
                out.tls.push(SiteTls {
                    id: site.id.clone(),
                    name: draft.name.clone(),
                    names: names.clone(),
                    port,
                    credentials,
                });
            } else {
                out.http_bindings
                    .insert(site.id.clone(), (draft.name.clone(), port));
            }
            out.content.push_str(&body);
            out.content.push_str("}\n");
        }
    }
    Ok(out)
}
