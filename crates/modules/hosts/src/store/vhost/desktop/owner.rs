//! Old vhost names and numeric IDs share one wildcard. Never claim a
//! different server block on the strength of a filename or comment alone.
use super::*;

#[derive(Default)]
struct Block {
    depth: usize,
    opened: bool,
    names: bool,
    http: bool,
    https: bool,
}

fn listen_port(binding: &str) -> Option<u16> {
    binding
        .strip_prefix("*:")
        .unwrap_or(binding)
        .parse()
        .ok()
        .or_else(|| {
            binding
                .parse::<std::net::SocketAddr>()
                .ok()
                .map(|address| address.port())
        })
}

impl Block {
    fn directive(&mut self, line: &str, end: char, site: &SiteDraft) -> Result<()> {
        let body = line.trim();
        match end {
            '{' => {
                if self.depth == 0 {
                    if self.opened || body != "server" {
                        return Err(conflict());
                    }
                    self.opened = true;
                }
                self.depth += 1;
            }
            '}' if self.depth > 0 && body.is_empty() => self.depth -= 1,
            ';' if self.depth > 1 => (),
            ';' if self.depth == 1 => {
                let mut parts = body.split_whitespace();
                match parts.next() {
                    Some("server_name") => {
                        let names: BTreeSet<_> = parts.collect();
                        if self.names || names != site.names().collect() {
                            return Err(conflict());
                        }
                        self.names = true;
                    }
                    Some("listen") => {
                        let port = parts.next().and_then(listen_port).ok_or_else(conflict)?;
                        if parts.any(|word| word == "ssl") {
                            if !site.use_ssl || port != site.https_port {
                                return Err(conflict());
                            }
                            self.https = true;
                        } else {
                            if port != site.http_port {
                                return Err(conflict());
                            }
                            self.http = true;
                        }
                    }
                    _ => (),
                }
            }
            _ => return Err(conflict()),
        }
        Ok(())
    }
}

pub(super) fn verify(text: &str, site: &SiteDraft) -> Result<()> {
    let mut block = Block::default();
    let mut body = String::new();
    let mut comment = false;
    let mut quote = None;
    let mut escaped = false;
    for ch in text.chars() {
        if comment {
            if ch == '\n' {
                comment = false;
                body.push(' ');
            }
        } else if escaped {
            body.push(ch);
            escaped = false;
        } else if ch == '\\' {
            body.push(ch);
            escaped = true;
        } else if let Some(end) = quote {
            body.push(ch);
            if ch == end {
                quote = None;
            }
        } else if matches!(ch, '"' | '\'') {
            body.push(ch);
            quote = Some(ch);
        } else if ch == '#' {
            comment = true;
        } else if matches!(ch, '{' | '}' | ';') {
            block.directive(&body, ch, site)?;
            body.clear();
        } else {
            body.push(ch);
        }
    }
    // Nginx/Host.ts only writes the TLS listener when both paths exist.
    // Parked rows with manual certificates may omit the pair entirely.
    let tls = site.use_ssl && !site.cert.as_os_str().is_empty() && !site.key.as_os_str().is_empty();
    if !body.trim().is_empty()
        || block.depth != 0
        || !block.http
        || !block.names
        || tls != block.https
        || quote.is_some()
        || escaped
    {
        return Err(conflict());
    }
    Ok(())
}

fn includes(line: &str, p: &str) -> bool {
    let line = line.trim();
    line == format!("include \"{p}\";")
        || line == format!("include '{p}';")
        || line == format!("include {p};")
}

/// Only a compiled rule that still matches the registration belongs to this
/// transaction. Preserve a hand-edited file and any shared include in place.
pub(super) fn rule(index: &Index, file: &ConfigFile, site: &Site) -> Result<Option<Tracked>> {
    let name = filename(&file.path)?;
    let path = index.server.join("vhost/rewrite").join(name);
    let needle = path_value(&path);
    if file.text.lines().filter(|l| includes(l, &needle)).count() != 1
        || !path.is_symlink() && !path.try_exists()?
    {
        return Ok(None);
    }
    files::checked_private_file(&path, index.server)?;
    let rule = files::read_config(&path, index.server)?;
    if rule.text.trim()
        != site
            .draft
            .nginx_rewrite
            .as_deref()
            .unwrap_or_default()
            .trim()
    {
        return Ok(None);
    }
    let shared = |path: &Path| {
        files::checked_private_file(path, index.server)
            .and_then(|_| files::read_config(path, index.server))
            .map_or(true, |other| {
                other.text.contains(name) || other.text.contains("rewrite/*")
            })
    };
    let main = index.server.join("nginx/common/conf/nginx.conf");
    if (main.is_symlink() || main.try_exists()?) && shared(&main) {
        return Ok(None);
    }
    for stem in &index.files {
        let path = index
            .server
            .join("vhost/nginx")
            .join(format!("{stem}.conf"));
        if path != file.path && shared(&path) {
            return Ok(None);
        }
    }
    Ok(Some(Tracked::new(rule)?))
}

pub(super) fn relocate(text: &str, from: &str, to: &Path) -> String {
    text.split_inclusive('\n')
        .map(|line| {
            if includes(line, from) {
                line.replacen(from, &path_value(to), 1)
            } else {
                line.to_owned()
            }
        })
        .collect()
}
