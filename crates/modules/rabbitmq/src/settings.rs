use super::*;
use crate::document::Documents;
use std::collections::BTreeSet;

#[derive(Clone)]
pub(super) struct Settings {
    pub name: String,
    pub epmd: u16,
    pub dist: u16,
    pub amqp: u16,
    pub web: u16,
}
impl Settings {
    pub fn ports(&self) -> [u16; 4] {
        [self.epmd, self.dist, self.amqp, self.web]
    }
    pub fn parse(text: &str, doc: &Documents, install: &discovery::Install) -> Result<Self> {
        let mut value = Self {
            name: "rabbit@localhost".into(),
            epmd: 14369,
            dist: 25672,
            amqp: 5672,
            web: 15672,
        };
        for (index, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let bad = || {
                Error::new(
                    "config",
                    format!(
                        "Invalid or unsupported RabbitMQ assignment on line {}",
                        index + 1
                    ),
                )
            };
            let (key, raw) = line.split_once('=').ok_or_else(bad)?;
            let raw = raw.trim();
            let val = raw
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .or_else(|| raw.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
                .unwrap_or(raw);
            let port = || {
                val.parse::<u16>()
                    .ok()
                    .filter(|n| *n >= 1024)
                    .ok_or_else(bad)
            };
            match key.trim().strip_prefix("RABBITMQ_").unwrap_or(key.trim()) {
                "NODE_IP_ADDRESS" if val == "127.0.0.1" => {}
                "NODENAME"
                    if val.strip_suffix("@localhost").is_some_and(|n| {
                        !n.is_empty()
                            && n.len() <= 80
                            && n.bytes()
                                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                    }) =>
                {
                    value.name = val.into()
                }
                "LOG_BASE" if Path::new(val) == doc.log_dir => {}
                "MNESIA_BASE" if Path::new(val) == doc.data => {}
                "ENABLED_PLUGINS_FILE" if Path::new(val) == doc.plugins => {}
                "PLUGINS_DIR" if Path::new(val) == install.plugins => {}
                "NODE_PORT" => value.amqp = port()?,
                "DIST_PORT" => value.dist = port()?,
                "ERL_EPMD_PORT" => value.epmd = port()?,
                "MANAGEMENT_PORT" => value.web = port()?,
                _ => return Err(bad()),
            }
        }
        if value.ports().into_iter().collect::<BTreeSet<_>>().len() != 4 {
            return Err(Error::new(
                "config",
                "RabbitMQ requires four distinct loopback ports",
            ));
        }
        Ok(value)
    }
}
