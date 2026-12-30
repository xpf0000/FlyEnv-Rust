//! Site registration adapts to Caddy and FrankenPHP's separate private owners.
use crate::SiteList;
use flyenv_module_api::sites::SiteTls;
use flyenv_shared::{Error, Result};
use std::{
    collections::BTreeMap,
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

    pub fn vhost_engine(self) -> crate::VhostEngine {
        match self {
            Self::Caddy => crate::VhostEngine::Caddy,
            Self::FrankenPhp => crate::VhostEngine::Frankenphp,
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

// Locate complete Caddy site blocks, retaining leading comments, snippets
// and unsupported syntax verbatim for the Caddyfile adapter to diagnose.
pub(crate) fn blocks(text: &str) -> Vec<(usize, usize, usize)> {
    let mut found = Vec::new();
    let mut start = None;
    let mut offset = 0;
    let mut depth = 0usize;
    let mut header = 0;
    for line in text.split_inclusive('\n') {
        let body = line.trim();
        let body = body
            .split_once(" #")
            .map_or(body, |(code, _)| code.trim_end());
        let next = offset + line.len();
        if !body.is_empty() && !body.starts_with('#') {
            if depth == 0 && (body.ends_with(',') || body.ends_with(" {")) {
                start.get_or_insert(offset);
            }
            if body.ends_with(" {") || body == "{" {
                if depth == 0 {
                    header = next;
                }
                depth += 1;
            } else if body == "}" && depth > 0 {
                depth -= 1;
                if depth == 0
                    && let Some(begin) = start.take()
                    && !text[begin..header].trim_start().starts_with('(')
                {
                    found.push((begin, header, next));
                }
            }
        }
        offset = next;
    }
    found
}

fn credentials(text: &str) -> Option<(String, PathBuf, PathBuf)> {
    let line = text
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("tls "))?;
    let mut rest = line.strip_prefix("tls ")?.trim_start();
    let mut file = || {
        let (name, next) = if let Some(rest) = rest.strip_prefix('"') {
            rest.split_once('"')?
        } else {
            rest.split_once(char::is_whitespace).unwrap_or((rest, ""))
        };
        rest = next.trim_start();
        (!name.is_empty() && name != "{").then(|| PathBuf::from(name))
    };
    Some((line.to_owned(), file()?, file()?))
}

pub(crate) fn site_header(header: &str) -> Option<(bool, u16, Vec<String>)> {
    let mut names = Vec::new();
    let mut listener = None;
    for address in header.trim().strip_suffix('{')?.split(',') {
        let address = address.trim();
        let ssl = address.starts_with("https://");
        let address = address
            .strip_prefix("https://")
            .or_else(|| address.strip_prefix("http://"))
            .unwrap_or(address);
        let (name, port) = if let Some((host, port)) = address.rsplit_once(':') {
            (host, port.parse::<u16>().ok()?)
        } else {
            (address, if ssl { 443 } else { 80 })
        };
        if listener
            .replace((ssl, port))
            .is_some_and(|prev| prev != (ssl, port))
        {
            return None;
        }
        if !name.is_empty() {
            names.push(name.to_owned());
        }
    }
    listener.map(|(ssl, port)| (ssl, port, names))
}

pub fn render_caddy(
    list: &SiteList,
    engine: CaddyEngine,
    logs: &Path,
    socket_for: impl Fn(crate::SitePhp<'_>) -> Result<PathBuf>,
) -> Result<CaddyHosts> {
    use crate::store::vhost::path_value;
    let owner = engine.vhost_engine();
    let mut out = CaddyHosts::default();
    for site in list.items.iter().filter(|site| !site.legacy_review) {
        let draft = &site.draft;
        let mut source = list.document(site, owner)?;
        let http = engine.http_port(draft);
        let https = engine.https_port(draft);
        let registered = [owner.addresses(draft, false), owner.addresses(draft, true)];
        if http == 0 && https == 0 {
            let sections = blocks(&source);
            if !sections.is_empty()
                && sections.iter().all(|&(start, middle, _)| {
                    let header = source[start..middle]
                        .trim()
                        .trim_end_matches('{')
                        .trim_end()
                        .replace("\r\n", "\n");
                    registered.contains(&header)
                })
            {
                continue;
            }
        }
        site.check_render_paths(&source, path)?;
        if !crate::store::valid_id(&site.id) {
            return Err(Error::new(
                "ownership",
                "The saved Caddy site directory or identity changed",
            ));
        }
        let id = &site.id;
        let file = path(&logs.join(format!("{id}.log")))?;
        let suffix = if engine == CaddyEngine::Caddy {
            "caddy"
        } else {
            "frankenphp"
        };
        let original = path_value(
            &list
                .vhost_base()
                .join(format!("vhost/logs/{id}.{suffix}.log")),
        );
        source = source.replace(&format!("import set-log {original}"), &format!(
            "log {{\n        output file {file} {{\n            roll_size 1gb\n            roll_keep 5\n            roll_keep_for 4320h\n        }}\n    }}"))
            .replace(&format!("output file \"{original}\""), &format!("output file {file}"));
        let php = owner.php(draft);
        if engine == CaddyEngine::Caddy && source.lines().any(|line| line.trim() == php) {
            let mut handler = String::new();
            if let Some(bin) = draft.php_runtime() {
                let socket = socket_for(bin)?;
                let socket = socket
                    .to_str()
                    .ok_or_else(|| Error::new("siteConfig", "Expected a UTF-8 PHP socket path"))?;
                writeln!(handler, "php_fastcgi {}", quote(&format!("unix/{socket}"))?)?;
            }
            handler.push_str("@php path *.php *.phtml *.phar\n        respond @php 404");
            source = source.replace(&php, &handler);
        }
        let proxies = draft.reverse_proxy.as_deref().unwrap_or_default();
        if !proxies.is_empty() {
            let generated = owner.proxy_block(proxies);
            if source.contains(&generated) {
                if proxies.len() > 64 {
                    return Err(Error::new(
                        "proxy",
                        "A site can use up to 64 reverse proxy rules",
                    ));
                }
                let mut adapted = String::new();
                for proxy in proxies {
                    let matcher = matcher(&proxy.path)?;
                    let upstream = upstream(proxy.url.trim())?;
                    writeln!(
                        adapted,
                        "    reverse_proxy {matcher} {upstream} {{\n        header_up X-Real-IP {{remote}}\n        header_up X-Forwarded-For {{remote}}\n        header_up X-Forwarded-Proto {{scheme}}\n    }}"
                    )?;
                }
                source = source.replace(&generated, adapted.trim_end());
            }
        }
        let mut cursor = 0;
        for (start, middle, end) in blocks(&source) {
            out.content.push_str(&source[cursor..start]);
            cursor = end;
            let header = &source[start..middle];
            let mut body = source[middle..end].to_owned();
            if let Some((secure, port, names)) = site_header(header) {
                let configured = if secure { https } else { http };
                if configured < crate::MIN_WEB_PORT
                    && header
                        .trim()
                        .trim_end_matches('{')
                        .trim_end()
                        .replace("\r\n", "\n")
                        == registered[usize::from(secure)]
                {
                    if configured > 0 {
                        out.warnings.push(format!(
                            "{}: binding {} port {configured} needs separate authorization",
                            draft.name,
                            engine.label()
                        ));
                    }
                    continue;
                }
                let name = names
                    .iter()
                    .find(|&s| s == &draft.name)
                    .or_else(|| names.first())
                    .unwrap_or(&draft.name)
                    .clone();
                if secure {
                    let pair = credentials(&body).map(|(line, cert, key)| {
                        body = body.replacen(
                            &line,
                            &format!("tls \"__flyenv_cert_{id}__\" \"__flyenv_key_{id}__\""),
                            1,
                        );
                        (cert, key)
                    });
                    out.tls.push(SiteTls {
                        id: id.clone(),
                        name,
                        names,
                        port,
                        credentials: pair,
                    });
                } else {
                    out.http_bindings.insert(id.clone(), (name, port));
                }
            }
            out.content.push_str(header);
            if !body
                .lines()
                .any(|line| line.trim_start().starts_with("bind "))
            {
                out.content.push_str("    bind 127.0.0.1\n");
            }
            if body.contains("@canonicalPath {") {
                out.content.push_str("    @hidden path /.git /.git/* /.svn /.svn/* /.user.ini /.htaccess\n    respond @hidden 404\n");
            }
            out.content.push_str(&body);
        }
        out.content.push_str(&source[cursor..]);
        out.content.push('\n');
    }
    Ok(out)
}

#[cfg(test)]
#[test]
fn caddy_first_site_includes_non_web_projects_and_uses_stable_ids() -> Result<()> {
    let home = tempfile::tempdir()?;
    let root = home.path().canonicalize()?;
    let sites = crate::Sites::open(&root)?;
    let initial = sites.list()?;
    let draft = serde_json::from_value(serde_json::json!({
        "name":"same.test","alias":"","root":root,"httpPort":19009,"httpsPort":0,
        "caddyPort":19010,"useSsl":false,"cert":"","key":"","phpBin":null
    }))
    .unwrap();
    let mut list = sites.save(&initial.revision, None, draft)?;
    assert!(sites.only_site_at(&list.revision)?);
    assert!(!sites.only_site_at(&initial.revision)?);
    let id = list.items[0].id.clone();
    let render =
        |rows: &SiteList| render_caddy(rows, CaddyEngine::Caddy, &root, |_| unreachable!());
    let before = render(&list)?;
    list.items[0].draft.name = "renamed.test".into();
    let renamed = render(&list)?;
    for snapshot in [before, renamed] {
        assert!(snapshot.content.contains(&format!("/{id}.log")));
    }
    list.items[0].id = "second".into();
    list.items[0].draft.name = "same.test".into();
    let next = render(&list)?;
    assert!(next.content.contains("/second.log"));
    assert!(!next.content.contains(&format!("/{id}.log")));
    let path = root.join("hosts/host.json");
    let mut rows: Vec<serde_json::Value> = serde_json::from_slice(&std::fs::read(&path)?).unwrap();
    rows.push(serde_json::json!({"type":"node","id":"other"}));
    std::fs::write(path, serde_json::to_vec(&rows).unwrap())?;
    let current = sites.list()?;
    assert_eq!(current.items.len(), 1);
    assert!(!sites.only_site_at(&current.revision)?);
    assert!(!sites.only_site_at(&list.revision)?);
    Ok(())
}
