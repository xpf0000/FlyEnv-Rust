//! Only parsed, reconstructed directives reach the engine. Ownership of
//! listeners, document roots, secrets, scripts and proxies stays with it.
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
