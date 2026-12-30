//! A saved registration, not an incoming draft, identifies a former leaf.
//! Failure is best effort and cannot overturn an already committed edit.
use super::*;

fn references(row: &Value, cert: &Path, key: &Path) -> bool {
    ["cert", "key"].into_iter().any(|field| {
        let candidate = path(&row["ssl"], field);
        if candidate.as_os_str().is_empty() {
            return false;
        }
        let matches = |file: &Path| file == cert || file == key;
        matches(&candidate) || candidate.canonicalize().is_ok_and(|file| matches(&file))
    })
}

impl Sites {
    // Even a committed registration may be rejected by the Web engines.
    // Never remove the credentials of a running plan that needs rollback.
    pub(crate) fn release_applied_leaf(&self, saved: &mut SiteList) {
        if let Some(site) = saved.retired_leaf.take()
            && saved.apply_error.is_none()
        {
            let _ = self.release_site_leaf(&saved.revision, &site);
        }
    }

    fn release_site_leaf(&self, revision: &str, site: &Site) -> Result<()> {
        use crate::certificates::registered;
        if registered::assigned_directory(&self.directory, &site.id, &site.draft).is_none() {
            return Ok(());
        }
        self.release_leaf(
            revision,
            &site.id,
            &site.draft.cert,
            &site.draft.key,
            |_| Ok(registered::check(&self.directory, site)?.is_some()),
        )
    }

    pub(super) fn release_leaf(
        &self,
        revision: &str,
        id: &str,
        cert: &Path,
        key: &Path,
        validate: impl FnOnce(&Path) -> Result<bool>,
    ) -> Result<()> {
        let Some(dir) = cert.parent() else {
            return Ok(());
        };
        let root = &self.directory.path;
        if !valid_id(id)
            || dir.parent() != Some(root.join("certificates/sites").join(id).as_path())
            || !dir
                .file_name()
                .and_then(|v| v.to_str())
                .and_then(|v| v.strip_prefix("leaf-"))
                .is_some_and(|v| !v.is_empty())
            || cert != dir.join("site.crt")
            || key != dir.join("site.key")
        {
            return Ok(());
        }
        let _guard = lock(&self.edit)?;
        let doc = self.read_for_preview()?;
        if doc.revision != revision
            || doc.rows.iter().any(|row| references(row, cert, key))
            || dir.canonicalize()? != dir
        {
            return Ok(());
        }
        const NAMES: [&str; 3] = ["site.key", "site.crt", "certificate.json"];
        #[cfg(windows)]
        use flyenv_platform::windows_private::PendingRemoval;
        #[cfg(windows)]
        let receipts = NAMES
            .iter()
            .map(|name| PendingRemoval::capture(&dir.join(name)))
            .collect::<std::io::Result<Vec<_>>>()?;
        if !validate(dir)? {
            return Ok(());
        }
        #[cfg(unix)]
        {
            let relative = dir
                .strip_prefix(root)
                .map_err(|e| Error::new("ownership", e))?;
            files::remove_private_files(root, relative, &NAMES.map(str::to_owned))?;
        }
        #[cfg(windows)]
        PendingRemoval::remove(receipts)?;
        // Never recursively remove the directory, a sibling generation or the CA.
        let _ = std::fs::remove_dir(dir);
        Ok(())
    }
}
