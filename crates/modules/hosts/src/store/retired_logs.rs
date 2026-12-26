use super::{Sites, id, valid_id};
use flyenv_core::files;
use flyenv_shared::{Error, Result, lock, preferences};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub enum SiteLogOwner {
    Nginx,
    Apache,
    Caddy,
    FrankenPhp,
}

impl SiteLogOwner {
    pub(super) const ALL: [Self; 4] = [Self::Nginx, Self::Apache, Self::Caddy, Self::FrankenPhp];

    pub(super) fn directory(self) -> &'static str {
        match self {
            Self::Nginx => "hosts/vhost/logs",
            Self::Apache => "apache",
            Self::Caddy => "caddy",
            Self::FrankenPhp => "frankenphp",
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Nginx => "Nginx",
            Self::Apache => "Apache",
            Self::Caddy => "Caddy",
            Self::FrankenPhp => "FrankenPHP",
        }
    }

    fn journal(self) -> &'static str {
        match self {
            Self::Nginx => "removed-nginx-site-logs.json",
            Self::Apache => "removed-site-logs.json",
            Self::Caddy => "removed-caddy-site-logs.json",
            Self::FrankenPhp => "removed-frankenphp-site-logs.json",
        }
    }
}

impl Sites {
    fn read_log_removals(&self, owner: SiteLogOwner) -> Result<BTreeSet<String>> {
        let root = &self.directory.path;
        let path = root.join(owner.journal());
        if !path.is_symlink() && !path.try_exists()? {
            return Ok(BTreeSet::new());
        }
        let private = files::checked_private_file(&path, root)?;
        let text = files::read_config(&private, root)?.text;
        let ids: BTreeSet<String> =
            serde_json::from_str(&text).map_err(|e| Error::new("sites", e))?;
        if ids.iter().any(|key| !valid_id(key)) {
            return Err(Error::new(
                "sites",
                "Invalid site ID in pending log removals",
            ));
        }
        Ok(ids)
    }

    fn write_log_removals(&self, owner: SiteLogOwner, ids: &BTreeSet<String>) -> Result<()> {
        preferences::write(&self.directory.path, owner.journal(), ids)
            .map_err(|e| Error::new("sites", e))?;
        Ok(())
    }

    // The caller holds the registration edit lock and has verified the revision and ID.
    pub(super) fn mark_log_removal(&self, owner: SiteLogOwner, key: &str) -> Result<()> {
        let mut ids = self.read_log_removals(owner)?;
        if ids.insert(key.to_owned()) {
            self.write_log_removals(owner, &ids)?;
        }
        Ok(())
    }

    pub fn pending_log_removals(&self, owner: SiteLogOwner) -> Result<BTreeSet<String>> {
        let _edit = lock(&self.edit)?;
        let mut ids = self.read_log_removals(owner)?;
        if ids.is_empty() {
            return Ok(ids);
        }
        // A failed or interrupted host.json write may leave the registration intact.
        let count = ids.len();
        for present in self.read()?.rows.iter().filter_map(id) {
            ids.remove(&present);
        }
        if ids.len() != count {
            self.write_log_removals(owner, &ids)?;
        }
        Ok(ids)
    }

    pub fn finish_log_removals(
        &self,
        owner: SiteLogOwner,
        finished: &BTreeSet<String>,
    ) -> Result<()> {
        if !finished.is_empty() {
            let _edit = lock(&self.edit)?;
            let mut ids = self.read_log_removals(owner)?;
            ids.retain(|id| !finished.contains(id));
            self.write_log_removals(owner, &ids)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interrupted_registration_removal_preserves_an_existing_numeric_id() {
        let temp = tempfile::tempdir().unwrap();
        let sites = Sites::open(temp.path()).unwrap();
        let registration = sites.directory.path.join("host.json");
        // The intent was flushed before an interrupted host.json replacement.
        std::fs::write(
            registration,
            r#"[{"id":123,"type":"php","name":"kept.test"}]"#,
        )
        .unwrap();
        sites.mark_log_removal(SiteLogOwner::Apache, "123").unwrap();
        drop(sites);
        let restored = Sites::open(temp.path()).unwrap();
        assert!(
            restored
                .pending_log_removals(SiteLogOwner::Apache)
                .unwrap()
                .is_empty()
        );
        assert!(
            restored
                .read_log_removals(SiteLogOwner::Apache)
                .unwrap()
                .is_empty()
        );
        assert_eq!(restored.list().unwrap().items[0].id, "123");
    }
}
