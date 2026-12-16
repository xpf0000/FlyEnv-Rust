//! Per-query name precedence. Never merge a removed site into persistent state.
use crate::Sites;
use std::{
    collections::{HashMap, HashSet},
    fs,
    net::Ipv4Addr,
    path::PathBuf,
    time::{Duration, Instant},
};
type Addresses = HashMap<String, Ipv4Addr>;
pub(super) struct Rules {
    configured: Addresses,
    system: Addresses,
    hosts_file: PathBuf,
    refreshed: Option<Instant>,
    sites: Sites,
    last_sites: std::sync::Arc<HashSet<String>>,
    local: Ipv4Addr,
}

fn hosts(text: &str, local: Ipv4Addr) -> Addresses {
    let mut result = Addresses::new();
    for line in text.lines() {
        let mut fields = line
            .split('#')
            .next()
            .unwrap_or_default()
            .split_whitespace();
        let Some(address) = fields.next() else {
            continue;
        };
        let address = match address {
            "::1" | "127.0.0.1" | "localhost" => local,
            value => match value.parse() {
                Ok(ip) => ip,
                Err(_) => continue,
            },
        };
        for host in fields {
            result.insert(key(host), address);
        }
    }
    result
}
pub(super) fn key(name: &str) -> String {
    name.trim_end_matches('.').to_ascii_lowercase()
}

impl Rules {
    pub(super) fn new(
        configured: Addresses,
        sites: Sites,
        local: Ipv4Addr,
        hosts_file: PathBuf,
    ) -> Self {
        Self {
            configured: configured
                .into_iter()
                .map(|(name, ip)| (key(&name), ip))
                .collect(),
            system: Addresses::new(),
            hosts_file,
            refreshed: None,
            sites,
            last_sites: Default::default(),
            local,
        }
    }
    fn find(&self, name: &str, sites: &HashSet<String>) -> Option<Ipv4Addr> {
        if sites.contains(name) {
            Some(self.local)
        } else {
            self.system
                .get(name)
                .or_else(|| self.configured.get(name))
                .copied()
        }
    }
    pub(super) fn lookup(&mut self, name: &str) -> flyenv_shared::Result<Option<Ipv4Addr>> {
        if self
            .refreshed
            .is_none_or(|t| t.elapsed() >= Duration::from_secs(60))
        {
            if let Ok(text) = fs::read_to_string(&self.hosts_file) {
                self.system = hosts(&text, self.local)
            }
            self.refreshed = Some(Instant::now());
        }
        let name = key(name);
        // Preserve independent local rules on a transient site-store error.
        // Do not send unknown private hostnames upstream until the store recovers.
        let refresh = (self.sites)();
        if let Ok(sites) = &refresh {
            self.last_sites = sites.clone()
        }
        let sites = &self.last_sites;
        if let Some(address) = self.find(&name, sites) {
            return Ok(Some(address));
        }
        let mut tail = name.as_str();
        loop {
            if let Some(address) = self.find(&format!("*.{tail}"), sites) {
                return Ok(Some(address));
            }
            let Some((_, shorter)) = tail.split_once('.') else {
                return refresh.map(|_| None);
            };
            tail = shorter;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    #[test]
    fn sites_system_configured_and_most_specific_wildcard() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("hosts");
        fs::write(
            &file,
            "::1\talias.test # not.test\n10.0.0.2 valid.test localhost.test\n",
        )
        .unwrap();
        let local = Ipv4Addr::new(192, 168, 1, 2);
        let ip = Ipv4Addr::new(10, 0, 0, 3);
        let entries = Arc::new(Mutex::new(Arc::new(HashSet::from(["valid.test".into()]))));
        let current = entries.clone();
        let mut r = Rules::new(
            Addresses::from([
                ("valid.test".into(), ip),
                ("*.group.test".into(), ip),
                ("*.inner.group.test".into(), local),
            ]),
            Arc::new(move || Ok(current.lock().unwrap().clone())),
            local,
            file.clone(),
        );
        assert_eq!(r.lookup("VALID.TEST.").unwrap(), Some(local));
        *entries.lock().unwrap() = Arc::default();
        assert_eq!(
            r.lookup("valid.test").unwrap(),
            Some(Ipv4Addr::new(10, 0, 0, 2))
        );
        assert_eq!(r.lookup("alias.test").unwrap(), Some(local));
        assert_eq!(r.lookup("not.test").unwrap(), None);
        fs::write(file, "").unwrap();
        r.refreshed = None;
        assert_eq!(r.lookup("valid.test").unwrap(), Some(ip));
        assert_eq!(r.lookup("group.test").unwrap(), Some(ip));
        assert_eq!(r.lookup("a.b.inner.group.test").unwrap(), Some(local));
    }
}

#[test]
fn a_broken_site_store_does_not_disable_local_dns_or_leak_unknown_names() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("hosts");
    fs::write(&file, "192.0.2.1 system.test").unwrap();
    let local = Ipv4Addr::LOCALHOST;
    let mut r = Rules::new(
        Addresses::from([("configured.test".into(), local)]),
        std::sync::Arc::new(|| Ok(std::sync::Arc::new(HashSet::from(["site.test".into()])))),
        local,
        file,
    );
    assert_eq!(r.lookup("site.test").unwrap(), Some(local));
    r.sites = std::sync::Arc::new(|| Err(flyenv_shared::Error::new("sites", "invalid")));
    assert_eq!(r.lookup("site.test").unwrap(), Some(local));
    assert_eq!(r.lookup("configured.test").unwrap(), Some(local));
    assert_eq!(
        r.lookup("system.test").unwrap(),
        Some(Ipv4Addr::new(192, 0, 2, 1))
    );
    assert!(r.lookup("unknown.test").is_err());
    r.sites = std::sync::Arc::new(|| Ok(Default::default()));
    assert_eq!(r.lookup("site.test").unwrap(), None);
}
