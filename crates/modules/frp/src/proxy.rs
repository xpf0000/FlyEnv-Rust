mod block;
#[cfg(test)]
mod tests;

use crate::profiles::Lang;
use flyenv_shared::Result;
use serde::{Deserialize, Serialize};
use toml::{Table, Value};

#[derive(Serialize)]
pub struct Proxies {
    pub profile: String,
    pub rows: Vec<ProxyRow>,
}

fn tcp() -> String {
    "tcp".to_owned()
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct ProxyRow {
    pub name: String,
    #[serde(rename = "type", default = "tcp")]
    pub kind: String,
    #[serde(rename = "localIP")]
    pub local_ip: String,
    pub local_port: i64,
    pub remote_port: i64,
    pub custom_domains: Vec<String>,
    pub crt_path: String,
    pub key_path: String,
    pub multiplexer: String,
    pub editable: bool,
}

const MANAGED: &[&str] = &[
    "name",
    "type",
    "localIP",
    "localPort",
    "remotePort",
    "customDomains",
    "multiplexer",
];
const PLUGIN: &[&str] = &[
    "type",
    "localAddr",
    "crtPath",
    "keyPath",
    "hostHeaderRewrite",
];

fn supported(kind: &str) -> bool {
    matches!(kind, "tcp" | "udp" | "http" | "https" | "tcpmux")
}

fn field<'a>(table: &'a Table, key: &str) -> &'a str {
    table.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn number(table: &Table, key: &str) -> i64 {
    table
        .get(key)
        .and_then(Value::as_integer)
        .or_else(|| field(table, key).parse().ok())
        .unwrap_or_default()
}

impl ProxyRow {
    fn from_table(row: &Table) -> Self {
        let cert = row
            .get("plugin")
            .and_then(Value::as_table)
            .filter(|p| field(p, "type") == "https2http");
        let endpoint = cert
            .and_then(|p| field(p, "localAddr").rsplit_once(':'))
            .filter(|(host, port)| !host.is_empty() && port.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|(host, port)| {
                Some((
                    host.strip_prefix('[')
                        .and_then(|s| s.strip_suffix(']'))
                        .unwrap_or(host),
                    port.parse().ok()?,
                ))
            });
        let (ip, port) = endpoint.unwrap_or_else(|| {
            (
                row.get("localIP")
                    .and_then(Value::as_str)
                    .unwrap_or("127.0.0.1"),
                number(row, "localPort"),
            )
        });
        let kind = field(row, "type");
        Self {
            name: field(row, "name").to_owned(),
            kind: kind.to_owned(),
            local_ip: ip.to_owned(),
            local_port: port,
            remote_port: number(row, "remotePort"),
            custom_domains: row
                .get("customDomains")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
            crt_path: cert
                .map(|p| field(p, "crtPath"))
                .unwrap_or_default()
                .to_owned(),
            key_path: cert
                .map(|p| field(p, "keyPath"))
                .unwrap_or_default()
                .to_owned(),
            multiplexer: field(row, "multiplexer").to_owned(),
            editable: supported(kind) && (!row.contains_key("plugin") || cert.is_some()),
        }
    }

    fn normalize(mut self, lang: Lang) -> Result<Self> {
        self.name = self.name.trim().to_owned();
        if self.name.is_empty() {
            return Err(lang.error("nameRequired"));
        }
        if !self
            .name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        {
            return Err(lang.error("invalidName"));
        }
        if !supported(&self.kind) {
            return Err(lang.with("unknownType", "{type}", &self.kind));
        }
        self.local_ip = self.local_ip.trim().to_owned();
        if self.local_ip.is_empty() {
            self.local_ip = "127.0.0.1".to_owned();
        }
        if !self
            .local_ip
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-:%".contains(&b))
        {
            return Err(lang.error("invalidIp"));
        }
        self.custom_domains = self
            .custom_domains
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect();
        let remote = matches!(self.kind.as_str(), "tcp" | "udp");
        if !remote && self.custom_domains.is_empty() {
            return Err(lang.with("domainRequired", "{type}", &self.kind));
        }
        if remote && !self.custom_domains.is_empty() {
            return Err(lang.with("domainsUnsupported", "{type}", &self.kind));
        }
        for domain in &self.custom_domains {
            if domain.contains("://") || domain.contains(char::is_whitespace) {
                return Err(lang.with("invalidDomain", "{domain}", domain));
            }
        }
        self.crt_path = self.crt_path.trim().to_owned();
        self.key_path = self.key_path.trim().to_owned();
        if self.crt_path.is_empty() != self.key_path.is_empty() {
            return Err(lang.error("certPair"));
        }
        if !self.crt_path.is_empty() && self.kind != "https" {
            return Err(lang.error("certNeedsHttps"));
        }
        if self.kind == "tcpmux"
            && !self.multiplexer.is_empty()
            && self.multiplexer.trim() != "httpconnect"
        {
            return Err(lang.error("muxProtocol"));
        }
        if !(1..=65535).contains(&self.local_port) {
            return Err(lang.with("portRange", "{label}", lang.text("localPort")));
        }
        if remote && !(1..=65535).contains(&self.remote_port) {
            return Err(lang.with("portRange", "{label}", lang.text("remotePort")));
        }
        Ok(self)
    }

    fn replacement(&self, old: Option<&Table>, lang: Lang) -> Result<Table> {
        let mut next = old.cloned().unwrap_or_default();
        if let Some(row) = old {
            if !Self::from_table(row).editable {
                return Err(lang.error("editInFile"));
            }
            if field(row, "type") != self.kind
                && row
                    .keys()
                    .any(|k| k != "plugin" && !MANAGED.contains(&k.as_str()))
            {
                return Err(lang.error("changeTypeInFile"));
            }
        }
        for key in MANAGED {
            next.remove(*key);
        }
        next.insert("name".into(), self.name.clone().into());
        next.insert("type".into(), self.kind.clone().into());
        if self.kind == "tcpmux" {
            next.insert("multiplexer".into(), "httpconnect".into());
        }
        if !self.custom_domains.is_empty() {
            next.insert(
                "customDomains".into(),
                Value::Array(
                    self.custom_domains
                        .iter()
                        .cloned()
                        .map(Value::String)
                        .collect(),
                ),
            );
        }
        let mut plugin = next
            .remove("plugin")
            .and_then(|v| {
                if let Value::Table(p) = v {
                    Some(p)
                } else {
                    None
                }
            })
            .unwrap_or_default();
        if self.crt_path.is_empty() {
            if plugin.keys().any(|k| !PLUGIN.contains(&k.as_str())) {
                return Err(lang.error("customPlugin"));
            }
            next.insert("localIP".into(), self.local_ip.clone().into());
            next.insert("localPort".into(), self.local_port.into());
            if matches!(self.kind.as_str(), "tcp" | "udp") {
                next.insert("remotePort".into(), self.remote_port.into());
            }
        } else {
            let host = if self.local_ip.contains(':') {
                format!("[{}]", self.local_ip)
            } else {
                self.local_ip.clone()
            };
            plugin.insert("type".into(), "https2http".into());
            plugin.insert(
                "localAddr".into(),
                format!("{host}:{}", self.local_port).into(),
            );
            plugin.insert("crtPath".into(), self.crt_path.clone().into());
            plugin.insert("keyPath".into(), self.key_path.clone().into());
            plugin
                .entry("hostHeaderRewrite")
                .or_insert_with(|| self.local_ip.clone().into());
            next.insert("plugin".into(), Value::Table(plugin));
        }
        Ok(next)
    }
}

fn document(content: &str, lang: Lang) -> Result<(Table, Vec<Table>)> {
    // TOML diagnostics include source lines, which may contain credentials.
    let mut doc = content
        .parse::<Table>()
        .map_err(|_| lang.error("unsupportedToml"))?;
    let rows = match doc.remove("proxies") {
        None => Vec::new(),
        Some(Value::Array(rows)) => rows
            .into_iter()
            .map(|row| match row {
                Value::Table(t) => Ok(t),
                _ => Err(lang.error("invalidProxyArray")),
            })
            .collect::<Result<Vec<_>>>()?,
        _ => return Err(lang.error("invalidProxyArray")),
    };
    Ok((doc, rows))
}

pub(crate) fn parse(content: &str, lang: Lang) -> Result<Vec<ProxyRow>> {
    Ok(document(content, lang)?
        .1
        .iter()
        .map(ProxyRow::from_table)
        .collect())
}

pub(crate) fn edit(
    content: &str,
    name: Option<&str>,
    input: Option<ProxyRow>,
    lang: Lang,
) -> Result<String> {
    let (doc, mut rows) = document(content, lang)?;
    let index = if let Some(name) = name {
        if name.is_empty() {
            return Err(lang.error("invalidProxyName"));
        }
        let mut matches = rows
            .iter()
            .enumerate()
            .filter(|(_, r)| field(r, "name") == name);
        let (i, _) = matches.next().ok_or_else(|| lang.error("proxyMissing"))?;
        if matches.next().is_some() {
            return Err(lang.error("duplicateProxies"));
        }
        Some(i)
    } else if input.is_none() {
        return Err(lang.error("invalidProxy"));
    } else {
        None
    };
    let old = index.and_then(|i| rows.get(i));
    let next = if let Some(input) = input {
        let proxy = input.normalize(lang)?;
        if rows
            .iter()
            .enumerate()
            .any(|(i, r)| Some(i) != index && field(r, "name") == proxy.name)
        {
            return Err(lang.with("proxyExists", "{name}", &proxy.name));
        }
        Some(proxy.replacement(old, lang)?)
    } else {
        None
    };
    let out = block::rewrite(content, index, rows.len(), old, next.as_ref(), lang)?;
    let at = index.unwrap_or(rows.len());
    rows.splice(at..at + usize::from(index.is_some()), next);
    if document(&out, lang)? != (doc, rows) {
        return Err(lang.error("unsupportedToml"));
    }
    Ok(out)
}
