//! Ordinary site edits change the fields owned by the form. They do not
//! regenerate a previous file from today's template.
use super::{
    Engine, SiteDraft,
    render::{credentials, names, path_value},
};

fn rules_changed(old: &SiteDraft, new: &SiteDraft) -> bool {
    old.reverse_proxy.as_deref().unwrap_or_default()
        != new.reverse_proxy.as_deref().unwrap_or_default()
}

impl Engine {
    pub(super) fn update(self, text: String, old: &SiteDraft, new: &SiteDraft) -> String {
        self.edit_fields(text, old, new, true)
    }

    pub(super) fn edit_fields(
        self,
        text: String,
        old: &SiteDraft,
        new: &SiteDraft,
        refresh_proxies: bool,
    ) -> String {
        if matches!(self, Self::Caddy | Self::Frankenphp) {
            return self.update_caddy(&text, Some(old), new);
        }

        // Match the previous generated value as a whole directive. A user's
        // extra Directory, location, certificate, alias or comment is distinct.
        let mut fields = Vec::new();
        let mut pair = |line: &dyn Fn(&SiteDraft) -> String| {
            let before = line(old);
            let after = line(new);
            if before != after {
                fields.push((before, after));
            }
        };
        pair(&|d| self.php(d));
        if self == Self::Nginx {
            pair(&|d| format!("server_name {};", names(d).join(" ")));
            pair(&|d| format!("listen {};", d.http_port));
            pair(&|d| format!("listen {} ssl;", d.https_port));
            pair(&|d| format!("listen {} ssl http2;", d.https_port));
            pair(&|d| format!("root \"{}\";", path_value(&d.root)));
            for gap in ["    ", " "] {
                pair(&|d| format!("ssl_certificate{gap}\"{}\";", path_value(&d.cert)));
                pair(&|d| format!("ssl_certificate_key{gap}\"{}\";", path_value(&d.key)));
            }
        } else {
            pair(&|d| format!("ServerAlias {}", names(d).join(" ")));
            pair(&|d| format!("ServerName {}", d.name));
            pair(&|d| format!("ServerName SSL.{}", d.name));
            pair(&|d| format!("<VirtualHost *:{}>", d.apache_port.unwrap_or(80)));
            pair(&|d| format!("<VirtualHost *:{}>", d.apache_https_port.unwrap_or(443)));
            pair(&|d| format!("DocumentRoot \"{}\"", path_value(&d.root)));
            pair(&|d| format!("<Directory \"{}\">", path_value(&d.root)));
            pair(&|d| format!("SSLCertificateFile \"{}\"", path_value(&d.cert)));
            pair(&|d| format!("SSLCertificateKeyFile \"{}\"", path_value(&d.key)));
        }
        let mut output = String::with_capacity(text.len());
        let mut changed = rules_changed(old, new);
        let mut depth = 0usize;
        for line in text.split_inclusive('\n') {
            let body = line.trim();
            if depth <= 1
                && let Some((_, value)) = fields.iter().find(|(prev, _)| body == prev)
            {
                output.push_str(&line.replacen(body, value, 1));
                changed = true;
            } else {
                output.push_str(line);
            }
            if self == Self::Nginx && !body.starts_with('#') {
                if body.ends_with('{') {
                    depth += 1;
                }
                if body == "}" {
                    depth = depth.saturating_sub(1);
                }
            }
        }
        if changed && (refresh_proxies || rules_changed(old, new)) {
            self.proxies(output, new.reverse_proxy.as_deref().unwrap_or_default())
        } else {
            output
        }
    }

    pub(super) fn update_caddy(
        self,
        text: &str,
        before: Option<&SiteDraft>,
        new: &SiteDraft,
    ) -> String {
        let old = before.unwrap_or(new);
        let rules = new.reverse_proxy.as_deref().unwrap_or_default();
        let old_php = self.php(old);
        let php = self.php(new);
        let root = |d: &SiteDraft| format!("root * \"{}\"", path_value(&d.root));
        let tls = |d: &SiteDraft| format!("tls {}", credentials(d));
        let (old_root, old_tls) = (root(old), tls(old));
        let mut output = String::with_capacity(text.len());
        let mut cursor = 0;
        let changed = before.is_none() || rules_changed(old, new);
        let mut managed = [false; 2];
        let mut sections = Vec::new();
        for (start, middle, end) in crate::caddy::blocks(text) {
            let header = &text[start..middle];
            let Some((secure, _, hosts)) = crate::caddy::site_header(header) else {
                continue;
            };
            if !hosts.iter().any(|s| old.names().any(|name| s == name)) {
                continue;
            }
            let marked = Self::contains_proxy(&text[middle..end]);
            managed[usize::from(secure)] |= marked;
            sections.push((start, middle, end, secure, marked));
        }

        for (start, middle, end, secure, marked) in sections {
            let header = &text[start..middle];
            output.push_str(&text[cursor..start]);
            cursor = end;
            let nl = if header.contains("\r\n") {
                "\r\n"
            } else {
                "\n"
            };
            let prev = self.addresses(old, secure).replace('\n', nl);
            let registered = header.trim().trim_end_matches('{').trim_end() == prev;
            if registered {
                output.push_str(&header.replacen(
                    &prev,
                    &self.addresses(new, secure).replace('\n', nl),
                    1,
                ));
            } else {
                // Hand-edited headers (for instance a custom port) survive.
                output.push_str(header);
            }
            let mut body = String::new();
            let mut depth = 0usize;
            for line in text[middle..end].split_inclusive('\n') {
                let value = line.trim();
                if depth == 0 && value == old_root && old.root != new.root {
                    body.push_str(&line.replacen(value, &root(new), 1));
                } else if depth == 0
                    && value == old_tls
                    && (old.cert != new.cert || old.key != new.key)
                {
                    body.push_str(&line.replacen(value, &tls(new), 1));
                } else if !old_php.is_empty() && value == old_php && php != old_php {
                    body.push_str(&line.replacen(value, &php, 1));
                } else {
                    body.push_str(line);
                }
                if value == "}" {
                    depth = depth.saturating_sub(1);
                }
                if !value.starts_with('#') && (value.ends_with(" {") || value == "{") {
                    depth += 1;
                }
            }
            // A missing half has an identifiable managed peer. Do not
            // introduce proxies into a wholly hand-written document just
            // because it also contains file_server or php_server.
            let repair = registered
                && old.use_ssl
                && managed[usize::from(!secure)]
                && !managed[usize::from(secure)];
            if marked || repair || (registered && changed) {
                output.push_str(&self.caddy_proxies(&body, rules, changed));
            } else {
                output.push_str(&body);
            }
        }
        output.push_str(&text[cursor..]);
        output
    }
}
