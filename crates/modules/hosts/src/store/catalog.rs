//! Host/Index.vue and Host/Sort. One private registration covers both tabs.
//! Moving a PHP row must never swap Tomcat rows or discard opaque metadata.
use super::*;
use flyenv_module_api::service::Installation;
use std::sync::Arc;

fn portable_php(row: &mut Value, items: &[Installation]) {
    let Some(bin) = row["phpBin"].as_str() else {
        return;
    };
    let Some(install) = items.iter().find(|item| item.bin == Path::new(bin)) else {
        return;
    };
    let mut parts = install.version.split('.');
    let Some((major, minor)) = parts.next().zip(parts.next()) else {
        return;
    };
    if let Ok(code) = format!("{major}{minor}").parse::<u32>() {
        row["phpVersion"] = json!(code);
        row["phpVersionFull"] = json!(install.version);
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct Position {
    revision: String,
    id: String,
    is_top: bool,
    index: u32,
}

impl Sites {
    pub(crate) fn position_site(&self, args: Position) -> Result<SiteList> {
        self.update(Some(&args.revision), |doc| {
            let eligible = |row: &Value| is_web_site(row) && row["legacyReview"] != true;
            let mut rows = doc
                .rows
                .iter()
                .filter(|r| eligible(r))
                .cloned()
                .collect::<Vec<_>>();
            let at = rows
                .iter()
                .position(|row| id(row).as_deref() == Some(&args.id))
                .ok_or_else(|| Error::new("conflict", "Site changed. Reload before sorting."))?;
            let mut item = rows.remove(at);
            item["isTop"] = json!(args.is_top);
            let pinned = rows.iter().filter(|row| row["isTop"] == true).count();
            let index = args.index as usize;
            if index
                > if args.is_top {
                    pinned
                } else {
                    rows.len() - pinned
                }
            {
                return Err(Error::new(
                    "conflict",
                    "Site order changed. Reload before sorting.",
                ));
            }
            rows.insert(if args.is_top { index } else { pinned + index }, item);
            for (target, source) in doc.rows.iter_mut().filter(|r| eligible(r)).zip(rows) {
                *target = source;
            }
            Ok(())
        })
    }

    pub(crate) fn copy_mappings(&self) -> Result<String> {
        let _guard = lock(&self.edit)?;
        let doc = self.read_for_preview()?;
        // Unlike automatic publication, Copy groups the primary name and
        // aliases for each site on one IPv4 line, including localhost.
        let mut lines = Vec::new();
        for row in doc.rows.iter().filter(|row| row["legacyReview"] != true) {
            let aliases = row["alias"].as_str().unwrap_or_default();
            let names = row["name"]
                .as_str()
                .into_iter()
                .chain(aliases.split(|c: char| c.is_whitespace() || c == ',' || c == ';'))
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>();
            if !names.is_empty() {
                lines.push(format!("127.0.0.1     {}", names.join(" ")));
            }
        }
        Ok(lines.join("\n"))
    }

    pub(crate) fn export_sites(
        &self,
        versions: &dyn Fn() -> Option<Arc<[Installation]>>,
    ) -> Result<String> {
        let _guard = lock(&self.edit)?;
        let doc = self.read_for_preview()?;
        let ambiguous = doc.ambiguous_vhost_ids();
        #[cfg(target_os = "macos")]
        let index = vhost::desktop::Index::read(self)?;
        let mut rows = doc.rows.clone();
        let catalog = std::sync::OnceLock::new();
        for row in &mut rows {
            if !id(row).is_some_and(|key| ambiguous.contains(&key.to_ascii_lowercase())) {
                #[cfg(target_os = "macos")]
                let active = match (&index, Site::from_row(row)) {
                    (Some(idx), Some(site)) => idx.active(self, &doc, &site)?,
                    _ => None,
                };
                #[cfg(not(target_os = "macos"))]
                let active = None;
                self.snapshot_overrides(row, active)?;
            }
            if is_web_site(row) && row["phpBin"].is_string() {
                let list = catalog.get_or_init(versions);
                portable_php(row, list.as_deref().unwrap_or_default());
            }
        }
        serde_json::to_string(&rows).map_err(|e| Error::new("sites", e))
    }

    #[cfg(any(target_os = "macos", target_os = "linux", windows, test))]
    pub(crate) fn mappings_file(&self) -> Result<PathBuf> {
        let root = crate::registry::mappings_directory(self.application_root())?;
        files::checked_private_file(&root.join("app.hosts.txt"), &root)
    }

    // The original _initHost keeps this file even with system writes off.
    // Keep the registration order here, independent of the Helper's DNS set.
    pub(crate) fn save_mappings(&self, rows: &[Value], ipv6: bool) -> Result<()> {
        let text = crate::system_hosts::entries_for_families(rows, ipv6)?;
        let directory = crate::registry::mappings_directory(self.application_root())?;
        let root = directory.as_path();
        let path = root.join("app.hosts.txt");
        if path.try_exists()? {
            let checked = files::checked_private_file(&path, root)?;
            let old = files::read_config(&checked, root)?;
            if old.text != text {
                files::save_private_config(&checked, root, &text, &old.revision)?;
            }
        } else {
            let mut file = tempfile::NamedTempFile::new_in(root)?;
            file.write_all(text.as_bytes())?;
            file.as_file().sync_all()?;
            file.persist_noclobber(&path)
                .map_err(|e| Error::new("conflict", e.error))?;
        }
        Ok(())
    }
}

// Host/store.ts persists PWS-HOST-TAB even after the panel is closed.
#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Project {
    #[default]
    Php,
    Tomcat,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ProjectRequest {
    project: Option<Project>,
}

impl Sites {
    pub(crate) fn site_project(&self, args: ProjectRequest) -> Result<Project> {
        use flyenv_shared::preferences;
        const FILE: &str = "site-project.json";
        let _guard = lock(&self.edit)?;
        let root = &self.directory.path;
        let path = root.join(FILE);
        if path.is_symlink() || path.try_exists()? {
            files::checked_private_file(&path, root)?;
        }
        match args.project {
            Some(project) => preferences::write(root, FILE, project),
            None => preferences::read(root, FILE),
        }
        .map_err(|cause| Error::new("siteProject", cause))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reorder_only_within_project_and_group_and_keep_every_field() {
        let dir = tempfile::tempdir().unwrap();
        let sites = Sites::open(&dir.path().canonicalize().unwrap()).unwrap();
        let rows = json!([
            {"id":101, "name":"a.test", "alias":"alt.a.test, second.a.test", "isTop":true},
            {"id":501, "name":"tomcat.test", "type":"tomcat", "untouched":true},
            {"id":"b2", "name":"b.test", "nested":{"data":1}},
            {"id":"other", "name":"quarantine.test","legacyReview":true},
            {"id":"c3", "name":"c.test", "type":"php"}
        ]);
        let path = sites.directory.path.join("host.json");
        std::fs::write(&path, rows.to_string()).unwrap();
        assert_eq!(
            sites.copy_mappings().unwrap(),
            "127.0.0.1     a.test alt.a.test second.a.test\n127.0.0.1     tomcat.test\n127.0.0.1     b.test\n127.0.0.1     c.test"
        );
        assert!(sites.mappings_file().is_err());
        sites.dns.refresh(&sites).unwrap();
        let entries = sites.mappings_file().unwrap();
        let text = std::fs::read_to_string(&entries).unwrap();
        assert!(text.contains("alt.a.test") && !text.contains("quarantine.test"));
        let start = sites.list().unwrap();
        let position = |id: &str, revision: &str, is_top, index| {
            sites.position_site(Position {
                id: id.into(),
                revision: revision.into(),
                is_top,
                index,
            })
        };
        for (id, at) in [("501", 0), ("other", 0), ("c3", 2)] {
            assert!(position(id, &start.revision, true, at).is_err());
        }
        let pinned = position("b2", &start.revision, true, 0).unwrap();
        assert!(pinned.items[0].is_top && pinned.items[0].id == "b2");
        assert!(position("b2", &start.revision, false, 0).is_err());
        let after = position("b2", &pinned.revision, false, 1).unwrap();
        assert_eq!(
            std::fs::read_to_string(sites.mappings_file().unwrap()).unwrap(),
            text
        );
        assert_eq!(after.items[0].id, "101");
        assert_eq!(after.items[1].id, "c3");
        let saved: Value = serde_json::from_str(&sites.export_sites(&|| None).unwrap()).unwrap();
        assert_eq!(saved[1], rows[1]);
        assert_eq!(saved[3], rows[3]);
        assert_eq!(saved[4]["nested"]["data"], 1);
        assert_eq!(saved[4]["isTop"], false);
        #[cfg(unix)]
        {
            std::fs::remove_file(&entries).unwrap();
            std::os::unix::fs::symlink(&path, &entries).unwrap();
            sites.dns.refresh(&sites).unwrap();
            assert!(sites.mappings_file().is_err());
            assert_eq!(sites.list().unwrap().revision, after.revision);
        }
    }
}
