use super::{Sites, id, valid_id};
use flyenv_core::files;
use flyenv_shared::{Error, Result, lock, preferences};
use std::collections::BTreeSet;

const FILE: &str = "removed-site-logs.json";

impl Sites {
    fn read_log_removals(&self) -> Result<BTreeSet<String>> {
        let root = &self.directory.path;
        let path = root.join(FILE);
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
                "Invalid site ID in pending Apache log removals",
            ));
        }
        Ok(ids)
    }

    fn write_log_removals(&self, ids: &BTreeSet<String>) -> Result<()> {
        preferences::write(&self.directory.path, FILE, ids).map_err(|e| Error::new("sites", e))?;
        Ok(())
    }

    // The caller holds the registration edit lock and has verified the revision and ID.
    pub(super) fn mark_apache_log_removal(&self, key: &str) -> Result<()> {
        let mut ids = self.read_log_removals()?;
        if ids.insert(key.to_owned()) {
            self.write_log_removals(&ids)?;
        }
        Ok(())
    }

    pub fn pending_apache_log_removals(&self) -> Result<BTreeSet<String>> {
        let _edit = lock(&self.edit)?;
        let mut ids = self.read_log_removals()?;
        if ids.is_empty() {
            return Ok(ids);
        }
        // A failed or interrupted host.json write may leave the registration intact.
        let count = ids.len();
        for present in self.read()?.rows.iter().filter_map(id) {
            ids.remove(&present);
        }
        if ids.len() != count {
            self.write_log_removals(&ids)?;
        }
        Ok(ids)
    }

    pub fn finish_apache_log_removals(&self, finished: &BTreeSet<String>) -> Result<()> {
        if !finished.is_empty() {
            let _edit = lock(&self.edit)?;
            let mut ids = self.read_log_removals()?;
            ids.retain(|id| !finished.contains(id));
            self.write_log_removals(&ids)?;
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
        sites.mark_apache_log_removal("123").unwrap();
        drop(sites);
        let restored = Sites::open(temp.path()).unwrap();
        assert!(restored.pending_apache_log_removals().unwrap().is_empty());
        assert!(restored.read_log_removals().unwrap().is_empty());
        assert_eq!(restored.list().unwrap().items[0].id, "123");
    }
}
