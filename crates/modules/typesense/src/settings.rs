use super::*;
use std::collections::BTreeMap;

pub(super) const STORED: &str = "<stored-api-key>";
/// Retain every ordinary INI line verbatim. Secrets never enter template/read responses.
pub(super) fn map_keys(text: &str, mut key: impl FnMut(&str, &str) -> String) -> String {
    let mut output = String::with_capacity(text.len());
    let mut section = "";
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', '\r']);
        if let Some(name) = body
            .trim()
            .strip_prefix('[')
            .and_then(|v| v.strip_suffix(']'))
        {
            section = name.trim();
        }
        if let Some((left, value)) = body.split_once('=')
            && left.trim().eq_ignore_ascii_case("api-key")
        {
            output.push_str(left);
            output.push('=');
            output.push_str(&value[..value.len() - value.trim_start().len()]);
            output.push_str(&key(section, value.trim()));
            if !value.trim().is_empty() {
                output.push_str(&value[value.trim_end().len()..]);
            }
            output.push_str(&line[body.len()..]);
        } else {
            output.push_str(line);
        }
    }
    output
}
pub(super) struct Settings {
    pub key: String,
    pub data: PathBuf,
    pub api: u16,
    pub peer: u16,
    pub ini: String,
}
impl Settings {
    pub fn parse(root: &Path, text: &str) -> Result<Self> {
        let mut flat = BTreeMap::new();
        let mut server = BTreeMap::new();
        let mut section = "";
        for (index, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with([';', '#']) {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim();
                continue;
            }
            if !section.is_empty() && section != "server" {
                continue;
            }
            let fail = || {
                Error::new(
                    "config",
                    format!("Invalid Typesense setting on line {}", index + 1),
                )
            };
            let (name, raw) = line.split_once('=').ok_or_else(fail)?;
            let name = name.trim();
            let mut value = raw.trim();
            if let Some(v) = value.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
                value = v
            }
            if value.chars().any(char::is_control) {
                return Err(fail());
            }
            if section == "server" {
                server.insert(name, value);
            } else {
                flat.insert(name, value);
            }
        }
        flat.extend(server);
        for (name, value) in &flat {
            let supported = match *name {
                "api-key" | "data-dir" | "api-port" | "peering-port" | "cors-domains" => true,
                "api-address" | "listen-address" | "peering-address" => *value == "127.0.0.1",
                "enable-cors" | "enable-access-logging" | "enable-search-logging" => {
                    matches!(*value, "true" | "false")
                }
                "thread-pool-size" => value.parse::<u32>().is_ok_and(|n| n > 0),
                _ => false,
            };
            if !supported {
                return Err(Error::new(
                    "config",
                    "Unsupported option or non-loopback address in Typesense configuration",
                ));
            }
        }
        let key = flat
            .get("api-key")
            .copied()
            .filter(|s| {
                !s.is_empty()
                    && *s != STORED
                    && s.len() <= 4096
                    && s.bytes().all(|b| (32..127).contains(&b))
            })
            .ok_or_else(|| Error::new("key", "A valid Typesense API key is required"))?;
        let port = |k, default| -> Result<u16> {
            flat.get(k).map_or(Ok(default), |v| {
                v.parse::<u16>()
                    .ok()
                    .filter(|n| *n >= 1024)
                    .ok_or_else(|| Error::new("port", "Use an unprivileged loopback port"))
            })
        };
        let api = port("api-port", 8108)?;
        let peer = port("peering-port", 8107)?;
        if api == peer {
            return Err(Error::new("port", "API and peering need different ports"));
        }
        let raw = Path::new(flat.get("data-dir").copied().unwrap_or("data"));
        let relative = if raw.is_absolute() {
            raw.strip_prefix(root).map_err(|_| {
                Error::new("outsideRoot", "Select a private Typesense data directory")
            })?
        } else {
            raw
        };
        let mut segments = relative.components();
        let Some(std::path::Component::Normal(first)) = segments.next() else {
            return Err(Error::new("outsideRoot", "Use a private index directory"));
        };
        if ["home", "log", "runtime"]
            .iter()
            .any(|n| first == std::ffi::OsStr::new(n))
            || segments.any(|c| !matches!(c, std::path::Component::Normal(_)))
        {
            return Err(Error::new("outsideRoot", "Invalid private index directory"));
        }
        let data = root.join(relative);
        flat.remove("listen-address");
        flat.insert("api-address", "127.0.0.1");
        flat.insert("peering-address", "127.0.0.1");
        let data_text = data
            .to_str()
            .filter(|s| !s.chars().any(char::is_control))
            .ok_or_else(|| Error::new("path", "Typesense requires a UTF-8 data path"))?;
        flat.insert("data-dir", data_text);
        let mut ini = String::from("[server]\n");
        for (name, value) in flat {
            ini.push_str(name);
            ini.push_str(" = ");
            ini.push_str(value);
            ini.push('\n');
        }
        Ok(Self {
            key: key.into(),
            data,
            api,
            peer,
            ini,
        })
    }
}
