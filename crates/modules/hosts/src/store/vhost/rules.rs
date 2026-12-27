//! Compatibility parser for short fragments from earlier Rust releases and
//! untrusted backup fields. Never use it to gate a hand-edited site document.
use super::Engine;
use flyenv_shared::{Error, Result};
use std::collections::BTreeSet;

fn invalid(n: usize) -> Error {
    Error::new(
        "config",
        format!("Unsupported virtual host directive or value on line {n}"),
    )
}

fn indexes(values: &[&str]) -> bool {
    !values.is_empty()
        && values.iter().all(|s| {
            s.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
                && matches!(s.rsplit_once('.'), Some((_, "html" | "htm" | "php")))
        })
}

fn size(number: &str) -> bool {
    !number.is_empty()
        && number.bytes().all(|b| b.is_ascii_digit())
        && number.parse::<i32>().is_ok()
}

impl Engine {
    pub(super) fn parse(self, text: &str) -> Result<String> {
        let mut seen = BTreeSet::new();
        let mut content = String::new();
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let words = if self == Self::Nginx {
                line.strip_suffix(';').ok_or_else(|| invalid(n + 1))?
            } else {
                line
            };
            let parts = words.split_ascii_whitespace().collect::<Vec<_>>();
            let allowed = match (self, parts.as_slice()) {
                (Self::Nginx, ["index", rest @ ..])
                | (Self::Apache, ["DirectoryIndex", rest @ ..]) => indexes(rest),
                (Self::Nginx, ["client_max_body_size", limit]) => size(
                    limit
                        .strip_suffix(['k', 'K', 'm', 'M', 'g', 'G'])
                        .unwrap_or(limit),
                ),
                (Self::Nginx, ["gzip", "on" | "off"]) => true,
                (Self::Apache, ["LimitRequestBody", limit]) => size(limit),
                (Self::Caddy | Self::Frankenphp, ["encode", methods @ ..]) => {
                    !methods.is_empty()
                        && methods.iter().enumerate().all(|(i, m)| {
                            (matches!(*m, "gzip" | "zstd")
                                || (self == Self::Frankenphp && *m == "br"))
                                && !methods[..i].contains(m)
                        })
                }
                _ => false,
            };
            if !allowed || !seen.insert(parts[0]) {
                return Err(invalid(n + 1));
            }
            content.push_str(&parts.join(" "));
            if self == Self::Nginx {
                content.push(';');
            }
            content.push('\n');
        }
        if (self == Self::Nginx && !seen.contains("index"))
            || (self == Self::Apache && !seen.contains("DirectoryIndex"))
        {
            return Err(Error::new(
                "config",
                "A directory index is required in the managed site configuration",
            ));
        }
        Ok(content)
    }
}

impl Engine {
    // Preserve the previous release's overrides inside a complete document.
    pub(super) fn with_fragment(self, text: &str, fragment: &str) -> Result<String> {
        let fragment = self.parse(fragment)?;
        let prefix = match self {
            Self::Nginx => "index ",
            Self::Apache => "DirectoryIndex ",
            _ => "encode ",
        };
        let mut result = String::new();
        for line in text.split_inclusive('\n') {
            if line.trim_start().starts_with(prefix) {
                let indent = &line[..line.len() - line.trim_start().len()];
                for directive in fragment.lines() {
                    result.push_str(indent);
                    result.push_str(directive);
                    result.push('\n');
                }
            } else {
                result.push_str(line);
            }
        }
        Ok(result)
    }

    pub(super) fn expanded_template(self, ssl: bool, text: String) -> String {
        if !text.is_empty()
            && !text.contains(['{', '}', '<', '>'])
            && text
                .lines()
                .any(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
            && let Ok(full) = self.with_fragment(self.default_template(ssl), &text)
        {
            return full;
        }
        text
    }
}
