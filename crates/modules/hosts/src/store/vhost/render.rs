//! Site templates are edited in FlyEnv syntax. Substitute data exactly once,
//! so an apparent placeholder inside a project path never becomes a directive.
use super::*;
use crate::CaddyEngine;

fn expand(template: &str, fields: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut start = 0;
    for (pos, _) in template.match_indices(['#', 'i', 'S']) {
        if pos < start {
            continue;
        }
        if let Some((pattern, value)) = fields.iter().find(|(p, _)| template[pos..].starts_with(p))
        {
            out.push_str(&template[start..pos]);
            out.push_str(value);
            start = pos + pattern.len();
        }
    }
    out.push_str(&template[start..]);
    out
}

pub(crate) fn path_value(path: &Path) -> String {
    let value = path.to_string_lossy();
    #[cfg(windows)]
    let value = value.replace('\\', "/");
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

pub(super) fn names(draft: &SiteDraft) -> Vec<&str> {
    draft.names().collect::<BTreeSet<_>>().into_iter().collect()
}

pub(super) fn credentials(draft: &SiteDraft) -> String {
    if draft.cert.as_os_str().is_empty() || draft.key.as_os_str().is_empty() {
        "internal".into()
    } else {
        format!(
            "\"{}\" \"{}\"",
            path_value(&draft.cert),
            path_value(&draft.key)
        )
    }
}

fn minor(draft: &SiteDraft) -> Option<String> {
    if draft.php_bin.is_some() {
        let version = draft
            .details
            .as_ref()
            .and_then(|d| d.php_version_full.as_deref());
        let code = version.and_then(|v| {
            let mut parts = v.split('.');
            let (a, b) = (
                parts.next()?.parse::<u32>().ok()?,
                parts.next()?.parse::<u32>().ok()?,
            );
            Some(format!("{a}{b}"))
        });
        return Some(code.unwrap_or_else(|| "selected".into()));
    }
    draft.php_version.filter(|v| *v != 0).map(|v| v.to_string())
}

impl Engine {
    pub(crate) fn php(self, draft: &SiteDraft) -> String {
        match (self, minor(draft)) {
            (Self::Nginx, Some(v)) => format!("include enable-php-{v}.conf;"),
            (Self::Nginx, None) => "##Static Site Nginx##".into(),
            (Self::Apache, Some(v)) if cfg!(windows) => {
                format!("SetHandler \"proxy:fcgi://127.0.0.1:90{v}/\"")
            }
            (Self::Apache, Some(v)) => format!(
                "SetHandler \"proxy:unix:/tmp/phpwebstudy-php-cgi-{v}.sock|fcgi://localhost\""
            ),
            (Self::Apache, None) => "##Static Site Apache##".into(),
            (Self::Caddy, Some(v)) => format!("import enable-php-select {v}"),
            (Self::Caddy, None) => "##Static Site Caddy##".into(),
            (Self::Frankenphp, _) => String::new(),
        }
    }

    pub(crate) fn addresses(self, draft: &SiteDraft, secure: bool) -> String {
        let engine = if self == Self::Caddy {
            CaddyEngine::Caddy
        } else {
            CaddyEngine::FrankenPhp
        };
        let port = if secure {
            let port = engine.https_port(draft);
            format!(":{}", if port == 0 { 443 } else { port })
        } else {
            match engine.http_port(draft) {
                0 | 80 => String::new(),
                n => format!(":{n}"),
            }
        };
        let scheme = if secure { "https" } else { "http" };
        names(draft)
            .iter()
            .map(|name| format!("{scheme}://{name}{port}"))
            .collect::<Vec<_>>()
            .join(",\n")
    }

    pub(crate) fn generate(
        self,
        site: &Site,
        base: &Path,
        mut source: impl FnMut(bool) -> Result<String>,
    ) -> Result<String> {
        let draft = &site.draft;
        let aliases = names(draft).join(" ");
        let root = path_value(&draft.root);
        let logs = path_value(&base.join("vhost/logs"));
        let php = self.php(draft);
        let rules = draft.reverse_proxy.as_deref().unwrap_or_default();
        if matches!(self, Self::Caddy | Self::Frankenphp) {
            let logfile = format!("{logs}/{}.{}.log", site.id, self.name());
            let mut blocks = Vec::with_capacity(2);
            for secure in [false, true]
                .into_iter()
                .take(1 + usize::from(draft.use_ssl))
            {
                let body = expand(
                    &source(secure)?,
                    &[
                        ("##HOST-ALL##", &self.addresses(draft, secure)),
                        ("##LOG-PATH##", &logfile),
                        ("##ROOT##", &root),
                        ("##SSL##", &credentials(draft)),
                        ("import enable-php-select ##PHP-VERSION##", &php),
                        ("##PHP-VERSION##", &minor(draft).unwrap_or_default()),
                    ],
                );
                blocks.push(self.update_caddy(&body, None, draft));
            }
            return Ok(blocks.join("\n"));
        }

        let ssl = draft.use_ssl
            && !draft.cert.as_os_str().is_empty()
            && !draft.key.as_os_str().is_empty();
        let nginx = self == Self::Nginx;
        let name = if nginx { &site.id } else { &draft.name };
        let body = expand(
            &source(ssl)?,
            &[
                ("#Server_Root#", &root),
                ("#Server_Alias#", &aliases),
                ("#Server_Name#", name),
                ("#Server_ID#", &site.id),
                ("#Server_Cert#", &path_value(&draft.cert)),
                ("#Server_CertKey#", &path_value(&draft.key)),
                ("#Log_Path#", &logs),
                ("#Rewrite_Path#", &path_value(&base.join("vhost/rewrite"))),
                ("#Port_Nginx#", &draft.http_port.to_string()),
                ("#Port_Nginx_SSL#", &draft.https_port.to_string()),
                (
                    "#Port_Apache#",
                    &draft.apache_port.unwrap_or(80).to_string(),
                ),
                (
                    "#Port_Apache_SSL#",
                    &draft.apache_https_port.unwrap_or(443).to_string(),
                ),
                (
                    if nginx {
                        "include enable-php.conf;"
                    } else {
                        "SetHandler \"proxy:fcgi://127.0.0.1:9000\""
                    },
                    &php,
                ),
            ],
        );
        Ok(self.proxies(body, rules))
    }
}
