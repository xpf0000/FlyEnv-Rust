//! Host.ts inserts a delimited block at an engine-specific anchor. Text outside
//! these delimiters belongs to the user, including other proxy directives.
use super::{Engine, SiteProxy};

const BEGIN: &str = "#PWS-REVERSE-PROXY-BEGIN#";
const END: &str = "#PWS-REVERSE-PROXY-END#";

// Registration fields are data, not text typed into the configuration editor.
// Keep invalid rows editable without turning a line break into a new directive.
fn token(value: &str) -> String {
    value
        .chars()
        .map(|c| {
            if c.is_whitespace()
                || c.is_control()
                || matches!(
                    c,
                    '"' | '\'' | '\\' | ';' | '{' | '}' | '#' | '$' | '<' | '>' | '\x60'
                )
            {
                format!("%{:02X}", c as u32)
            } else {
                c.to_string()
            }
        })
        .collect()
}

impl Engine {
    pub(super) fn contains_proxy(body: &str) -> bool {
        let mut lines = body.lines().map(str::trim);
        lines.any(|s| s == BEGIN) && lines.any(|s| s == END)
    }

    pub(crate) fn proxy_block(self, rules: &[SiteProxy]) -> String {
        let mut lines = vec![BEGIN.to_string()];
        for rule in rules {
            let path = token(&rule.path);
            let url = token(&rule.url);
            lines.push(match self {
                Self::Nginx => format!(
                    r#"location ^~ {path} {{
      proxy_pass {url};
      proxy_set_header Host $http_host;
      proxy_set_header X-Real-IP $remote_addr;
      proxy_set_header X-Real-Port $remote_port;
      proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
      proxy_set_header X-Forwarded-Proto $scheme;
      proxy_set_header X-Forwarded-Host $host;
      proxy_set_header X-Forwarded-Port $server_port;
      proxy_set_header REMOTE-HOST $remote_addr;
      proxy_connect_timeout 60s;
      proxy_send_timeout 600s;
      proxy_read_timeout 600s;
      proxy_http_version 1.1;
      proxy_set_header Upgrade $http_upgrade;
    }}"#
                ),
                Self::Apache => format!(
                    r#"<IfModule mod_proxy.c>
    ProxyRequests Off
    SSLProxyEngine on
    ProxyPass {path} {url}
    ProxyPassReverse {path} {url}
    RequestHeader set Host "%{{Host}}e"
    RequestHeader set X-Real-IP "%{{REMOTE_ADDR}}e"
    RequestHeader set X-Forwarded-For "%{{X-Forwarded-For}}e"
    RequestHeader setifempty X-Forwarded-For "%{{REMOTE_ADDR}}e"
    </IfModule>"#
                ),
                Self::Caddy | Self::Frankenphp => format!(
                    r#"    reverse_proxy {path} {{
        to {url}
        header_up X-Real-IP {{remote}}
        header_up X-Forwarded-For {{remote}}
        header_up X-Forwarded-Proto {{scheme}}
    }}"#
                ),
            });
        }
        lines.push(END.to_string());
        lines.join("\n")
    }

    pub(super) fn proxies(self, mut content: String, rules: &[SiteProxy]) -> String {
        if let Some((_, rest)) = content.split_once(BEGIN)
            && let Some((body, _)) = rest.split_once(END)
        {
            let block = format!("{BEGIN}{body}{END}");
            content = content
                .replacen(&format!("\n{block}"), "", 1)
                .replacen(&block, "", 1);
        }
        if rules.is_empty() {
            return content;
        }
        let block = self.proxy_block(rules);
        let anchor = if self == Self::Nginx {
            "#REWRITE-END"
        } else {
            "</FilesMatch>"
        };
        let insert = format!("{anchor}\n{block}\n");
        content.replacen(anchor, &insert, 1)
    }

    // Only one site's body is passed in. Never pair a dangling HTTP marker
    // with an HTTPS end marker or edit a snippet elsewhere in the file.
    pub(super) fn caddy_proxies(self, body: &str, rules: &[SiteProxy], changed: bool) -> String {
        let nl = if body.contains("\r\n") { "\r\n" } else { "\n" };
        let block = || self.proxy_block(rules).replace('\n', nl) + nl;
        let mut start = None;
        let mut ranges = Vec::new();
        let mut offset = 0;
        let mut depth = 0usize;
        let mut anchor = None;
        let serve = if self == Self::Caddy {
            "file_server"
        } else {
            "php_server"
        };
        for line in body.split_inclusive('\n') {
            let next = offset + line.len();
            let trimmed = line.trim();
            match trimmed {
                BEGIN if depth == 0 && start.is_none() => start = Some(offset),
                END if depth == 0 => {
                    let Some(begin) = start.take() else {
                        return body.to_owned();
                    };
                    ranges.push(begin..next);
                }
                // Treat damaged delimiters as hand-edited content. An ordinary
                // edit of the other protocol must still update that protocol.
                BEGIN | END => return body.to_owned(),
                _ if !trimmed.starts_with('#') => {
                    let directive = trimmed
                        .split_once(" #")
                        .map_or(trimmed, |(s, _)| s.trim_end());
                    if depth == 0 && directive.split_whitespace().next() == Some(serve) {
                        anchor
                            .get_or_insert((offset, &line[..line.len() - line.trim_start().len()]));
                    }
                    if directive == "}" {
                        depth = depth.saturating_sub(1);
                    } else if directive.ends_with(" {") || directive == "{" {
                        depth += 1;
                    }
                }
                _ => {}
            }
            offset = next;
        }
        if start.is_some() {
            return body.to_owned();
        }
        let mut result = body.to_owned();
        if ranges.is_empty() {
            // The original edit could leave the second site without a block.
            // Fill it even on a comment-only edit with unchanged proxy rules.
            if let Some((pos, indent)) = anchor
                && !rules.is_empty()
            {
                let gap = format!("{indent}{nl}");
                let prefix = if body[..pos].ends_with(&gap) {
                    ""
                } else {
                    &gap
                };
                result.insert_str(pos, &format!("{prefix}{}", block()));
            }
        } else {
            for (i, range) in ranges.into_iter().enumerate().rev() {
                if i > 0 || (changed && rules.is_empty()) {
                    result.replace_range(range, "");
                } else if changed {
                    result.replace_range(range, &block());
                }
            }
        }
        result
    }
}
