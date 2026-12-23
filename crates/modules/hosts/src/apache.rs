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

pub fn render_apache(
    list: &SiteList,
    logs: &Path,
    socket_for: impl Fn(crate::SitePhp<'_>) -> Result<PathBuf>,
) -> Result<ApacheHosts> {
    let mut out = ApacheHosts::default();
    for site in list.items.iter().filter(|site| !site.legacy_review) {
        let draft = &site.draft;
        let mut http = draft.apache_port.unwrap_or(0);
        let mut https = if draft.use_ssl {
            draft.apache_https_port.unwrap_or(0)
        } else {
            0
        };
        for bound in [&mut http, &mut https] {
            if (1..1024).contains(bound) {
                out.warnings.push(format!(
                    "{}: binding Apache port {} needs separate authorization",
                    draft.name, bound
                ));
                *bound = 0;
            }
        }
        if http == 0 && https == 0 {
            continue;
        }
        draft.check_render_paths()?;
        let root = quoted(&draft.root)?;
        if draft.root.canonicalize()? != draft.root {
            return Err(Error::new(
                "ownership",
                "The saved Apache site directory changed",
            ));
        }
        if https != 0 {
            for file in [&draft.cert, &draft.key] {
                if file.canonicalize()? != *file {
                    return Err(Error::new(
                        "ownership",
                        "The saved Apache certificate path changed",
                    ));
                }
            }
            out.certificates
                .push((site.id.clone(), draft.cert.clone(), draft.key.clone()));
        }
        let aliases = draft.names().skip(1).collect::<Vec<_>>().join(" ");
        let socket = match draft.php_runtime().map(&socket_for).transpose() {
            Ok(socket) => socket,
            Err(e) => {
                out.warnings.push(format!("{}: {}", draft.name, e.message));
                None
            }
        };
        out.fastcgi |= socket.is_some();
        out.ids.push(site.id.clone());
        let rules = draft.reverse_proxy.as_deref().unwrap_or_default();
        let (proxy, secure) = proxy_config(rules)?;
        out.proxy_http |= !rules.is_empty();
        out.proxy_tls |= secure;
        let errors = quoted(&logs.join(format!("{}-error_log", site.id)))?;
        let access = quoted(&logs.join(format!("{}-access_log", site.id)))?;
        for (port, tls) in [(http, false), (https, true)] {
            if port == 0 {
                continue;
            }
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
            let config = &mut out.content;
            writeln!(
                config,
                "<VirtualHost 127.0.0.1:{port}>\nServerName {}\nDocumentRoot {root}",
                draft.name
            )?;
            if !aliases.is_empty() {
                writeln!(config, "ServerAlias {aliases}")?;
            }
            writeln!(
                config,
                "ErrorLog {errors}\nCustomLog {access} \"%h %l %u %t \\\"%r\\\" %>s %b\""
            )?;
            if tls {
                writeln!(
                    config,
                    "SSLEngine on\nSSLProtocol all -SSLv2 -SSLv3 -TLSv1 -TLSv1.1\nSSLCertificateFile \"tls-{0}.crt\"\nSSLCertificateKeyFile \"tls-{0}.key\"",
                    site.id
                )?;
            }
            writeln!(
                config,
                "<Directory {root}>\nOptions None\nAllowOverride None\nRequire all granted\nDirectoryIndex index.php index.html index.htm default.php default.html default.htm\n</Directory>"
            )?;
            config.push_str("<LocationMatch \"(?i)(?:^|/)(?:\\.git|\\.svn)(?:/|$)\">\nRequire all denied\n</LocationMatch>\n<FilesMatch \"(?i)^(?:\\.user\\.ini|\\.htaccess|\\.project|LICENSE|README\\.md)$\">\nRequire all denied\n</FilesMatch>\n");
            if let Some(socket) = &socket {
                let handler =
                    PathBuf::from(format!("proxy:unix:{}|fcgi://localhost/", socket.display()));
                writeln!(
                    config,
                    "<FilesMatch \"(?i)\\.php$\">\nSetHandler {}\n</FilesMatch>",
                    quoted(&handler)?
                )?;
                config.push_str("<FilesMatch \"(?i)\\.(?:php[0-9s]|phtml|phar)$\">\nRequire all denied\n</FilesMatch>\n");
            } else {
                config.push_str("<FilesMatch \"(?i)\\.(?:php[0-9s]?|phtml|phar)$\">\nRequire all denied\n</FilesMatch>\n");
            }
            config.push_str(&proxy);
            config.push_str("</VirtualHost>\n");
        }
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
