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
            )
            .unwrap();
            if !aliases.is_empty() {
                writeln!(config, "ServerAlias {aliases}").unwrap();
            }
            writeln!(
                config,
                "ErrorLog {errors}\nCustomLog {access} \"%h %l %u %t \\\"%r\\\" %>s %b\""
            )
            .unwrap();
            if tls {
                writeln!(config,"SSLEngine on\nSSLProtocol all -SSLv2 -SSLv3 -TLSv1 -TLSv1.1\nSSLCertificateFile \"tls-{0}.crt\"\nSSLCertificateKeyFile \"tls-{0}.key\"", site.id).unwrap();
            }
            writeln!(config,"<Directory {root}>\nOptions None\nAllowOverride None\nRequire all granted\nDirectoryIndex index.php index.html index.htm default.php default.html default.htm\n</Directory>").unwrap();
            config.push_str("<LocationMatch \"(?i)(?:^|/)(?:\\.git|\\.svn)(?:/|$)\">\nRequire all denied\n</LocationMatch>\n<FilesMatch \"(?i)^(?:\\.user\\.ini|\\.htaccess|\\.project|LICENSE|README\\.md)$\">\nRequire all denied\n</FilesMatch>\n");
            if let Some(socket) = &socket {
                let handler =
                    PathBuf::from(format!("proxy:unix:{}|fcgi://localhost/", socket.display()));
                writeln!(
                    config,
                    "<FilesMatch \"(?i)\\.php$\">\nSetHandler {}\n</FilesMatch>",
                    quoted(&handler)?
                )
                .unwrap();
                config.push_str("<FilesMatch \"(?i)\\.(?:php[0-9s]|phtml|phar)$\">\nRequire all denied\n</FilesMatch>\n");
            } else {
                config.push_str("<FilesMatch \"(?i)\\.(?:php[0-9s]?|phtml|phar)$\">\nRequire all denied\n</FilesMatch>\n");
            }
            config.push_str("</VirtualHost>\n");
        }
    }
    Ok(out)
}
