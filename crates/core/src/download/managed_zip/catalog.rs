//! Catalog publication and the on-disk identity behind each admitted row.
use super::{
    BTreeMap, Error, ManagedDirectory, Packages, Path, Publisher, ReleaseInfo, Result, Selection,
    Snapshot, checked_private_file, flyenv, lock, record_state, snapshot,
};
use std::os::unix::fs::MetadataExt;

impl<P: Publisher> Packages<P> {
    pub fn catalog(&self, owner: &ManagedDirectory) -> Result<Vec<ReleaseInfo>> {
        let fetch = || -> Result<_> {
            let cache = owner.create_subdirectory(Path::new("cache"))?;
            let versions = P::sources(&cache)?;
            owner.create_subdirectory(Path::new(P::DIRECTORY))?;
            Ok(versions)
        };
        if self.rows.is_some() {
            // Serialize feed requests, including MCP. Keep the last admitted
            // table available for local scans while the network is pending.
            let _fill = lock(&self.feed)?;
            let versions = fetch()?;
            let mut catalog = lock(&self.catalog)?;
            return Self::inspect_catalog(owner, &mut catalog, versions);
        }
        // Single-transfer publishers keep their existing admission boundary.
        let mut catalog = lock(&self.catalog)?;
        Self::inspect_catalog(owner, &mut catalog, fetch()?)
    }

    pub(super) fn inspect_catalog(
        owner: &ManagedDirectory,
        catalog: &mut BTreeMap<String, Selection>,
        versions: Vec<(String, String)>,
    ) -> Result<Vec<ReleaseInfo>> {
        let root = owner.path.join(P::DIRECTORY);
        let mut entries = BTreeMap::new();
        let mut rows = Vec::new();
        for (version, url) in versions {
            if !P::valid(&version) || !P::accepts_url(&version, &url) {
                return Err(Error::new("source", "Invalid release version"));
            }
            let dir = root.join(P::dirname(&version));
            let desktop = flyenv::layout::<P>(owner, &version)?;
            let observed = if let Some(paths) = &desktop
                && !dir.try_exists()?
                && !dir.is_symlink()
            {
                paths.snapshot::<P>(&version)
            } else {
                snapshot::<P>(&root, &dir, &version)
            };
            let (state, removal_identity) = match observed {
                Ok(current) => {
                    let identity = current.identity()?;
                    (Some(current), Some(identity))
                }
                // Temporary I/O failure is not evidence of uninstallation. Never
                // reuse this snapshot for deletion without a fresh identity check.
                Err(e) if matches!(e.code, "permission" | "io") => (
                    catalog.get(&version).and_then(|entry| entry.state.clone()),
                    None,
                ),
                Err(_) => (None, None),
            };
            rows.push(ReleaseInfo {
                url: url.clone(),
                version: version.clone(),
                installed: state.is_some()
                    && P::INSTALL_MARKER.is_none_or(|name| {
                        checked_private_file(&dir.join(name), &dir)
                            .and_then(|path| Ok(path.metadata()?.mode() & 0o111 != 0))
                            .unwrap_or(false)
                    }),
                removal_identity,
                managed: state.is_some(),
            });
            entries.insert(version, Selection { url, state });
        }
        *catalog = entries;
        Ok(rows)
    }
    /// A provider with an independent transfer per release supplies its own
    /// catalog admission. Re-read the local identity even for offline removals.
    pub fn inspect_release(
        &self,
        owner: &ManagedDirectory,
        version: &str,
    ) -> Result<Option<String>> {
        if !P::valid(version) {
            return Err(Error::new("source", "Invalid release version"));
        }
        let mut catalog = lock(&self.catalog)?;
        let root = owner.create_subdirectory(Path::new(P::DIRECTORY))?;
        let dir = root.join(P::dirname(version));
        let state = if dir.try_exists()? {
            Some(snapshot::<P>(&root, &dir, version)?)
        } else {
            None
        };
        let identity = state.as_ref().map(Snapshot::identity).transpose()?;
        record_state::<P>(&mut catalog, version, state);
        Ok(identity)
    }
}
