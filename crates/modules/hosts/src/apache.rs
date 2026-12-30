//! Named Apache vhosts are rendered from the same saved site identity as Nginx.
//! Only Apache's private log directory and the PHP owner's socket enter the template.
use crate::SiteList;
use flyenv_shared::{Error, Result};
use std::{
    collections::BTreeMap,
    fmt::Write,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub struct ApacheHosts {
    pub content: String,
    pub listeners: BTreeMap<u16, bool>,
    pub ids: Vec<String>,
    pub certificates: Vec<(String, PathBuf, PathBuf)>,
    pub fastcgi: bool,
    pub proxy_http: bool,
    pub proxy_tls: bool,
    pub warnings: Vec<String>,
}

fn quoted(path: &Path) -> Result<String> {
    let value = path
        .to_str()
        .filter(|s| !s.is_empty() && !s.contains('$') && !s.chars().any(char::is_control))
        .ok_or_else(|| Error::new("path", "Apache cannot use this filesystem path"))?;
    Ok(format!(
        "\"{}\"",
        value.replace('\\', "\\\\").replace('"', "\\\"")
    ))
}

// Apache needs a global Listen for every vhost port. Discover it from the
// running document, including ports a user changed outside the site form.
fn ports(text: &str) -> impl Iterator<Item = u16> + '_ {
    text.lines()
        .filter_map(|line| {
            let line = line.split('>').next()?;
            let mut words = line.split_whitespace();
            words
                .next()?
                .eq_ignore_ascii_case("<VirtualHost")
                .then_some(words)
        })
        .flatten()
        .filter_map(|address| address.rsplit_once(':')?.1.parse::<u16>().ok())
}

pub fn render_apache(
    list: &SiteList,
    logs: &Path,
    socket_for: impl Fn(crate::SitePhp<'_>) -> Result<PathBuf>,
) -> Result<ApacheHosts> {
    use crate::{VhostEngine::Apache, store::vhost::path_value};
    let mut out = ApacheHosts::default();
    for site in list.items.iter().filter(|site| !site.legacy_review) {
        let draft = &site.draft;
        let mut http = draft.apache_port.unwrap_or(0);
        let mut https = if site.use_file_tls() {
            draft.apache_https_port.unwrap_or(0)
        } else {
            0
        };
        for port in [&mut http, &mut https] {
            if (1..crate::MIN_WEB_PORT).contains(port) {
                out.warnings.push(format!(
                    "{}: binding Apache port {} needs separate authorization",
                    draft.name, port
                ));
                *port = 0;
            }
        }
        let mut text = list.document(site, Apache)?;
        // A missing port in an older registration disables only the original
        // corresponding template block. Custom blocks may supply their own port.
        for (enabled, default) in [
            (http, draft.apache_port.unwrap_or(80)),
            (https, draft.apache_https_port.unwrap_or(443)),
        ] {
            let tag = format!("<VirtualHost *:{default}>");
            if enabled == 0
                && let Some(start) = text.find(&tag)
                && let Some(end) = text[start..].find("</VirtualHost>")
            {
                text.replace_range(start..start + end + "</VirtualHost>".len(), "");
            }
        }
        if text.trim().is_empty() {
            continue;
        }
        site.check_render_paths(&text, quoted)?;
        let id = &site.id;
        out.ids.push(id.clone());
        let cert = format!("SSLCertificateFile \"{}\"", path_value(&draft.cert));
        let key = format!("SSLCertificateKeyFile \"{}\"", path_value(&draft.key));
        if https != 0 && text.contains(&cert) && text.contains(&key) {
            out.certificates
                .push((id.clone(), draft.cert.clone(), draft.key.clone()));
            text = text
                .replace(&cert, &format!("SSLCertificateFile \"tls-{id}.crt\""))
                .replace(&key, &format!("SSLCertificateKeyFile \"tls-{id}.key\""));
        }
        let php = Apache.php(draft);
        if text.contains(&php) {
            let socket = match draft.php_runtime().map(&socket_for).transpose() {
                Ok(socket) => socket,
                Err(e) => {
                    out.warnings.push(format!("{}: {}", draft.name, e.message));
                    None
                }
            };
            let (handler, extensions) = if let Some(socket) = socket {
                let value =
                    PathBuf::from(format!("proxy:unix:{}|fcgi://localhost/", socket.display()));
                (
                    format!("SetHandler {}", quoted(&value)?),
                    "php[0-9s]|phtml|phar",
                )
            } else {
                ("Require all denied".to_owned(), "php[0-9s]?|phtml|phar")
            };
            text = text.replace(&php, &handler).replace("<FilesMatch \\.php$>", "<FilesMatch \"(?i)\\.php$\">")
                .replace("# File Access Restrictions", &format!(
                  "# File Access Restrictions\n    <LocationMatch \"(?i)(?:^|/)(?:\\.git|\\.svn)(?:/|$)\">\n        Require all denied\n    </LocationMatch>\n    <FilesMatch \"(?i)\\.(?:{extensions})$\">\n        Require all denied\n    </FilesMatch>"));
        }
        for suffix in ["error_log", "access_log"] {
            let name = format!("{id}-{suffix}");
            let original = list.vhost_base().join("vhost/logs").join(&name);
            text = text.replace(
                &format!("\"{}\"", path_value(&original)),
                &quoted(&logs.join(name))?,
            );
        }
        let rules = draft.reverse_proxy.as_deref().unwrap_or_default();
        if !rules.is_empty() {
            let generated = Apache.proxy_block(rules);
            if text.contains(&generated) {
                let (proxy, _) = proxy_config(rules)?;
                text = text.replace(&generated, &proxy);
            }
        }
        for block in text.split_inclusive("</VirtualHost>") {
            let tls = block
                .lines()
                .any(|line| line.trim().eq_ignore_ascii_case("SSLEngine on"));
            for port in ports(block) {
                if out
                    .listeners
                    .insert(port, tls)
                    .is_some_and(|existing| existing != tls)
                {
                    return Err(Error::new(
                        "port",
                        "Apache HTTP and HTTPS sites share a listener",
                    ));
                }
            }
        }
        let lower = text.to_ascii_lowercase();
        out.fastcgi |= lower.contains("fcgi://");
        out.proxy_http |= lower.contains("proxypass ") || lower.contains("requestheader ");
        out.proxy_tls |= lower.contains("sslproxyengine on") || lower.contains("sslengine on");
        writeln!(out.content, "{text}")?;
    }
    Ok(out)
}

// Apache matches ProxyPass rules in declaration order. Never interpolate a
// free-form URL into httpd.conf, even when the saved site predates validation.
fn proxy_config(rules: &[crate::SiteProxy]) -> Result<(String, bool)> {
    if rules.is_empty() {
        return Ok((String::new(), false));
    }
    let invalid = || {
        Error::new(
            "proxy",
            "Expected an absolute Apache path and an HTTP(S) URL without credentials, query or fragment",
        )
    };
    if rules.len() > 64 {
        return Err(Error::new("proxy", "Too many Apache reverse proxy rules"));
    }
    let mut config = String::from(
        "ProxyRequests Off\nProxyPreserveHost On\nRequestHeader unset X-Forwarded-For\nRequestHeader unset X-Forwarded-Host\nRequestHeader set X-Real-IP \"expr=%{REMOTE_ADDR}\"\n",
    );
    let mut secure = false;
    for rule in rules {
        let path = &rule.path;
        let raw = &rule.url;
        let safe = |s: &str| {
            s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"/._-~".contains(&c))
        };
        if !path.starts_with('/')
            || !safe(path)
            || path.split('/').any(|part| matches!(part, "." | ".."))
            || !raw
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"/._-~:[]".contains(&c))
        {
            return Err(invalid());
        }
        let url = url::Url::parse(raw).map_err(|_| invalid())?;
        if !(raw.starts_with("http://") || raw.starts_with("https://"))
            || !url.has_host()
            || !safe(url.path())
        {
            return Err(invalid());
        }
        secure |= url.scheme() == "https";
        let mut target = url.as_str().trim_end_matches('/').to_owned();
        if path.ends_with('/') {
            target.push('/');
        }
        writeln!(
            config,
            "ProxyPass \"{path}\" \"{target}\"\nProxyPassReverse \"{path}\" \"{target}\""
        )?;
    }
    if secure {
        config.push_str("SSLProxyEngine On\nSSLProxyVerify require\nSSLProxyCheckPeerName On\nSSLProxyCACertificateFile \"/etc/ssl/cert.pem\"\n");
    }
    Ok((config, secure))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn apache_proxy_rules_preserve_order_and_reject_config_injection() {
        let rule = |p: &str, u: &str| crate::SiteProxy {
            path: p.into(),
            url: u.into(),
        };
        let (text, secure) = proxy_config(&[
            rule("/api/", "https://example.org/base"),
            rule("/", "http://127.0.0.1:3000"),
        ])
        .unwrap();
        assert!(secure && text.contains("SSLProxyVerify require"));
        assert!(
            text.find("https://example.org/base/").unwrap()
                < text.find("http://127.0.0.1:3000/").unwrap()
        );
        assert_eq!(proxy_config(&[]).unwrap(), (String::new(), false));
        for item in [
            rule("/", "http://user@host"),
            rule("/", "file:///tmp"),
            rule("/../", "http://host"),
            rule("/\nInclude x", "http://host"),
            rule("/", "https://host/\""),
            rule("/", "https://host/${X}"),
        ] {
            assert!(proxy_config(&[item]).is_err());
        }
    }
}
