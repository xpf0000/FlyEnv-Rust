//! Editor files are input to a draft only. Nothing in this directory is ever
//! included by Nginx. Validation and rendering each require a compiled rule.
use super::*;
use crate::links::template_root;
use std::{fs, os::unix::fs::MetadataExt, path::Component};

mod cache;
pub(super) use cache::Cache;

#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Registration {
    id: String,
    revision: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Watch {
    site: Option<Registration>,
    known: Option<String>,
    catalog: Option<String>,
}

#[derive(Clone, Serialize)]
struct Template {
    path: String,
    stamp: String,
}

#[derive(Serialize)]
pub(crate) struct Snapshot {
    catalog: String,
    templates: Option<Vec<Template>>,
    stamp: String,
    content: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Selection {
    path: String,
}

fn stamp(info: &fs::Metadata) -> String {
    format!(
        "{}:{}:{}:{}:{}:{}:{}",
        info.dev(),
        info.ino(),
        info.size(),
        info.ctime(),
        info.ctime_nsec(),
        info.mtime(),
        info.mtime_nsec()
    )
}

fn managed(key: &str) -> Result<PathBuf> {
    if !valid_id(key) {
        return Err(Error::new("missing", "Unknown site"));
    }
    Ok(Path::new("vhost/managed/rewrite").join(format!("{key}.conf")))
}

fn existing(path: &Path, root: &Path) -> Result<Option<PathBuf>> {
    if !path.is_symlink() && !path.try_exists()? {
        return Ok(None);
    }
    files::checked_private_file(path, root).map(Some)
}

pub(super) fn ambiguous(doc: &Document, owner: Option<&str>, name: &str) -> bool {
    doc.rows.iter().any(|row| {
        let key = id(row);
        key.as_deref() != owner
            && (key.is_some_and(|s| s.eq_ignore_ascii_case(name))
                || row["name"]
                    .as_str()
                    .is_some_and(|s| s.eq_ignore_ascii_case(name)))
    })
}

fn available(paths: &[PathBuf], root: &Path) -> Result<Option<PathBuf>> {
    for path in paths {
        if let Some(p) = existing(path, root)? {
            return Ok(Some(p));
        }
    }
    Ok(None)
}

impl Sites {
    pub(crate) fn read_rewrite_template(&self, selection: Selection) -> Result<String> {
        let root = template_root(self)?;
        let name = Path::new(&selection.path);
        if name.as_os_str().is_empty()
            || !name
                .components()
                .all(|part| matches!(part, Component::Normal(_)))
        {
            return Err(Error::new("path", "Invalid rewrite template name"));
        }
        let path = files::checked_private_file(&root.join(name), &root)?;
        Ok(files::read_config(&path, &root)?.text)
    }

    pub(crate) fn rewrite_files(&self, watch: Watch) -> Result<Snapshot> {
        let (catalog, templates) = lock(&self.rewrite_cache)?
            .templates(&template_root(self)?, watch.catalog.as_deref())?;
        let mut reply = Snapshot {
            catalog,
            templates,
            stamp: String::new(),
            content: None,
        };
        let Some(site) = watch.site else {
            return Ok(reply);
        };
        let _guard = lock(&self.edit)?;
        let registry_path = crate::registry_path(self.application_root())?;
        let registry = registry_path
            .symlink_metadata()
            .map(|meta| stamp(&meta))
            .unwrap_or_default();
        if let Some(preview) = &lock(&self.rewrite_cache)?.preview
            && preview.unchanged(&site, &registry, watch.known.as_deref())
        {
            reply.stamp.clone_from(&preview.stamp);
            return Ok(reply);
        }
        #[cfg(test)]
        {
            lock(&self.rewrite_cache)?.preview_reads += 1;
        }
        let doc = self.read_for_preview()?;
        // A stale or non-editable row has no authorized source. Cache that
        // negative answer under the same registration and file metadata.
        let paths = if doc.revision == site.revision {
            self.rewrite_paths(&doc, &site.id)?.unwrap_or_default()
        } else {
            Vec::new()
        };
        if let Some(path) = available(&paths, self.application_root())? {
            reply.stamp = stamp(&path.symlink_metadata()?);
            let nginx = &doc.rows[doc.position(&site.id)?]["nginx"];
            if watch.known.as_ref() != Some(&reply.stamp)
                && nginx["flyenvRewriteObserved"].as_str() != Some(&reply.stamp)
            {
                reply.content = Some(files::read_config(&path, self.application_root())?.text);
            }
        }
        lock(&self.rewrite_cache)?.preview = Some(cache::Preview {
            registration: site,
            registry,
            paths,
            stamp: reply.stamp.clone(),
        });
        Ok(reply)
    }

    // A name in the new-site form has no registration. It cannot stand in
    // for another site's immutable ID or point at a claimed legacy name.
    pub(crate) fn unregistered_rewrite(&self, name: &str) -> Result<PathBuf> {
        if name.is_empty()
            || name.len() > 253
            || !name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b".-_".contains(&c))
        {
            return Err(Error::new("name", "Invalid site name"));
        }
        let _guard = lock(&self.edit)?;
        if ambiguous(&self.read_for_preview()?, None, name) {
            return Err(Error::new(
                "conflict",
                "Select the registered site to open this rewrite file",
            ));
        }
        let base = self.application_root();
        let path = base.join("vhost/rewrite").join(format!("{name}.conf"));
        existing(&path, base)?
            .ok_or_else(|| Error::new("open", format!("No local rewrite file for {name}")))
    }

    fn rewrite_paths(&self, doc: &Document, key: &str) -> Result<Option<Vec<PathBuf>>> {
        let row = &doc.rows[doc.position(key)?];
        let nginx = &row["nginx"];
        if row["legacyReview"] == true
            || (!nginx.is_null()
                && (!nginx.is_object()
                    || (!nginx["rewrite"].is_null()
                        && nginx["rewrite"] != ""
                        && crate::nginx::stored(nginx).is_none())))
            || doc
                .rows
                .iter()
                .filter_map(id)
                .any(|other| other != key && other.eq_ignore_ascii_case(key))
        {
            return Ok(None);
        }
        // #700. Managed files use only IDs. The legacy directory mixes IDs
        // and host names, so test for collisions in both directions.
        let mut paths = vec![self.directory.path.join(managed(key)?)];
        let legacy = self.application_root().join("vhost/rewrite");
        for name in std::iter::once(key).chain(
            row["name"]
                .as_str()
                .filter(|n| valid_name(n) && !n.contains('*')),
        ) {
            if !ambiguous(doc, Some(key), name) {
                paths.push(legacy.join(format!("{name}.conf")));
            }
        }
        Ok(Some(paths))
    }

    // Keep legacy and independently edited files byte-for-byte. A successful
    // editor save supersedes only the exact version shown in this drawer.
    // A later replacement must still be offered as a new draft on reopen.
    pub(super) fn remember_rewrite(
        &self,
        doc: &Document,
        key: &str,
        mut row: Value,
        observed: Option<&str>,
    ) -> Value {
        let Some(observed) = observed.filter(|s| !s.is_empty()) else {
            return row;
        };
        let base = self.application_root();
        if let Ok(Some(paths)) = self.rewrite_paths(doc, key)
            && let Ok(Some(path)) = available(&paths, base)
            && let Ok(info) = path.symlink_metadata()
            && observed == stamp(&info)
            && let Ok(file) = files::read_config(&path, base)
        {
            if row["nginx"]["rewrite"] != file.text {
                row["nginx"]["flyenvRewriteObserved"] = json!(observed);
            } else if let Some(fields) = row["nginx"].as_object_mut() {
                fields.remove("flyenvRewriteObserved");
            }
        }
        row
    }

    pub(crate) fn open_rewrite(&self, site: &Registration) -> Result<PathBuf> {
        let _guard = lock(&self.edit)?;
        let doc = self.read_for_preview()?;
        let conflict = || {
            Error::new(
                "conflict",
                "Reopen the current site before editing its rewrite file",
            )
        };
        if doc.revision != site.revision {
            return Err(conflict());
        }
        let paths = self.rewrite_paths(&doc, &site.id)?.ok_or_else(conflict)?;
        if let Some(path) = available(&paths, self.application_root())? {
            return Ok(path);
        }
        let root = &self.directory.path;
        let path = root.join(managed(&site.id)?);
        let row = &doc.rows[doc.position(&site.id)?];
        let rules = crate::nginx::stored(&row["nginx"]);
        // Match the managed Vhost editor: materialize an exchange file only
        // for a deliberate Open. Polling and cancelling never create it.
        let dir = self
            .directory
            .create_subdirectory(Path::new("vhost/managed/rewrite"))?;
        let mut file = tempfile::NamedTempFile::new_in(&dir)?;
        file.write_all(rules.unwrap_or_default().as_bytes())?;
        file.as_file().sync_all()?;
        if dir.canonicalize()? != dir {
            return Err(Error::new("ownership", "Rewrite directory changed"));
        }
        file.persist_noclobber(&path).map_err(|err| err.error)?;
        existing(&path, root)?.ok_or_else(conflict)
    }

    pub(super) fn refresh_open_rewrite(
        &self,
        key: &str,
        before: &str,
        current: &str,
        revision: &str,
        observed: Option<&str>,
    ) -> Result<()> {
        if current == before {
            return Ok(());
        }
        let _guard = lock(&self.edit)?;
        let root = &self.directory.path;
        let Some(path) = existing(&root.join(managed(key)?), root)? else {
            return Ok(());
        };
        if let Some(observed) = observed
            && observed != stamp(&path.symlink_metadata()?)
        {
            return Ok(());
        }
        let doc = self.read_for_preview()?;
        if doc.revision != revision || self.rewrite_paths(&doc, key)?.is_none() {
            return Ok(());
        }
        let saved = files::read_config(&path, root)?;
        if saved.text == before {
            files::save_private_config(&path, root, current, &saved.revision)?;
        }
        Ok(())
    }

    pub(super) fn remove_open_rewrite(&self, key: &str, expected: &str) -> Result<()> {
        let root = &self.directory.path;
        let Some(path) = existing(&root.join(managed(key)?), root)? else {
            return Ok(());
        };
        let file = files::read_config(&path, root)?;
        if file.text == expected {
            files::remove_private_files(
                root,
                Path::new("vhost/managed/rewrite"),
                &[format!("{key}.conf")],
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
