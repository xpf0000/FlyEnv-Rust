//! First reopen of the original desktop's single-server store. Never put
//! native release markers in an existing Consul data directory.
use super::*;
use flyenv_core::desktop_store::{self, History};
use std::sync::OnceLock;

pub(crate) struct Original {
    record: Record,
    history: History,
    bound: OnceLock<()>,
}

fn launched(text: &str, version: &str, node: &str) -> bool {
    let version = format!("Version: '{version}'");
    let node = format!("Node ID: '{node}'");
    let mut success = false;
    for session in text.split("==> Starting Consul agent...").skip(1) {
        let mut lines = session.lines().map(str::trim);
        let matches = lines.find(|s| s.starts_with("Version:")) == Some(version.as_str())
            && lines.find(|s| s.starts_with("Node ID:")) == Some(node.as_str())
            && lines.find(|s| s.starts_with("Server:")) == Some("Server: true (Bootstrap: true)");
        let mut running = false;
        let mut closed = false;
        let mut expired = false;
        for line in lines {
            if line.ends_with("agent: Consul agent running!") {
                running = true;
            } else if running && line.ends_with("agent: shutdown complete") {
                closed = true;
            } else if line.contains("agent: startup error:")
                && line.contains("server_rejoin_age_max")
            {
                expired = true;
            }
        }
        // The operator may have tried to reopen this node after Consul's
        // rejoin deadline. That refusal is never itself evidence of success.
        success = matches && (closed || (success && expired && !running));
    }
    success
}

fn metadata(data: &Path) -> Result<()> {
    let path = data.join("server_metadata.json");
    if !path.is_symlink() && !path.try_exists()? {
        // Consul documents manual removal for expired servers. Do not
        // implement that recovery here, nor infer freshness from absence.
        return Ok(());
    }
    desktop_store::trusted(&path)?;
    let text = files::read_config(&path, data)?.text;
    let value: serde_json::Value = serde_json::from_str(&text).map_err(|_| ownership())?;
    if !value["last_seen_unix"].as_i64().is_some_and(|n| n > 0) {
        return Err(ownership());
    }
    Ok(())
}

fn lock_path(data: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        let bolt = data.join("raft/raft.db");
        if bolt.is_file() {
            return bolt;
        }
    }
    data.join("raft/wal/wal-meta.db")
}

pub(super) fn available(data: &Path) -> Result<()> {
    let file = desktop_store::open_file(&lock_path(data))?;
    file.try_lock()
        .map_err(|_| Error::new("inUse", "Consul data is in use"))?;
    Ok(())
}

fn uuid(id: &str) -> bool {
    id.len() == 36
        && id.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            _ => b.is_ascii_hexdigit(),
        })
}

pub(super) fn record(data: &Path, major: &str) -> Result<Record> {
    if data.join(MARKER).is_symlink() || data.join(MARKER).try_exists()? {
        return Err(ownership());
    }
    desktop_store::check_tree(data)?;
    metadata(data)?;
    let id = node_id(data)?;
    if !uuid(&id) {
        return Err(ownership());
    }
    let file = data.join("node-id");
    #[cfg(unix)]
    let original = directory_id(&file)?;
    #[cfg(windows)]
    let original = windows_private::shared_file_index(&file)?;
    let (dev, ino) = directory_id(data)?;
    let wal = WalIdentity::read(data)?;
    raft::verify(&lock_path(data))?;
    Ok(Record {
        major: major.into(),
        dev,
        ino,
        original: Some(original),
        node_id: Some(id),
        wal: Some(wal),
    })
}

impl Original {
    fn read(m: &ConsulModule, bin: &Path, data: &Path, major: &str) -> Result<Self> {
        let install = m.verified_installation(bin)?;
        let root = desktop_store::installation(&m.owner.path, bin, &install.version)?;
        let config = root.join(format!("consul-{major}.json"));
        if install.major() != major
            || data != root.join(format!("consul-{major}-data"))
            || m.config_path(major)? != config
            || m.log_root()? != root
        {
            return Err(ownership());
        }
        desktop_store::trusted(&root)?;
        desktop_store::trusted(&config)?;
        settings::validated(&files::read_config(&config, &root)?.text)?;
        let record = record(data, major)?;
        let id = record.node_id.as_deref().ok_or_else(ownership)?;
        available(data)?;
        let history = History::read(
            &root,
            |v| v.split('.').next() == Some(major),
            |version, text| launched(text, version, id),
        )
        .map_err(|_| ownership())?;
        Ok(Self {
            record,
            history,
            bound: OnceLock::new(),
        })
    }
}

impl Registry {
    pub(super) fn preview(
        &self,
        m: &ConsulModule,
        bin: &Path,
        data: &Path,
        major: &str,
    ) -> Result<Option<Original>> {
        self.check_location(data)?;
        if self.records.contains_key(data) || fs::read_dir(data)?.next().is_none() {
            self.check(data, major)?;
            return Ok(None);
        }
        Ok(Some(Original::read(m, bin, data, major)?))
    }
}

impl plan::Plan {
    pub(crate) fn pending(&self) -> Option<&Original> {
        self.original.as_ref().filter(|o| o.bound.get().is_none())
    }
    pub(crate) fn before_spawn(&self, m: &ConsulModule) -> Result<()> {
        let major = self.install.major();
        if let Some(saved) = self.pending() {
            let now = Registry::read(&m.owner.path)?
                .preview(m, &self.bin, &self.data, major)?
                .ok_or_else(ownership)?;
            if now.record != saved.record || now.history != saved.history {
                return Err(ownership());
            }
        }
        Ok(())
    }

    pub(crate) fn bind_node(&self, m: &ConsulModule) -> Result<()> {
        let major = self.install.major();
        let Some(saved) = self.pending() else {
            return m.remember_node(&self.data, major);
        };
        let root = &m.owner.path;
        let mut db = Registry::read(root)?;
        db.check_location(&self.data)?;
        if db.records.contains_key(&self.data) || record(&self.data, major)? != saved.record {
            return Err(ownership());
        }
        self.require_current(m)?;
        flyenv_platform::command::check_active()?;
        db.records.insert(self.data.clone(), saved.record.clone());
        db.save(root)?;
        saved.bound.set(()).map_err(|_| ownership())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn require_one_whole_run_and_match_later_age_refusals() {
        let id = "12345678-1234-1234-1234-123456789abc";
        let header = format!(
            "==> Starting Consul agent...\n Version: '2.0.3'\n Node ID: '{id}'\n Server: true (Bootstrap: true)\n"
        );
        let run = format!("{header}agent: Consul agent running!\nagent: shutdown complete\n");
        let age = format!("{header}agent: startup error: server_rejoin_age_max\n");
        assert!(uuid(id));
        assert!(!uuid("------------------------------------"));
        assert!(launched(&run, "2.0.3", id));
        assert!(launched(&format!("{run}{age}{age}"), "2.0.3", id));
        assert!(!launched(&age, "2.0.3", id));
        assert!(!launched(&run, "2.0.4", id));
        assert!(!launched(&format!("{run}{header}"), "2.0.3", id));
        assert!(!launched(
            &format!("{run}{}", age.replace(id, "other")),
            "2.0.3",
            id
        ));
        assert!(!launched(
            &run.replace("!\n", &format!("!\n{header}")),
            "2.0.3",
            id
        ));
    }
}
