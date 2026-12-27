//! The shared host document owns IDs, revision checks and certificate staging.
//! Tomcat performs its own deployment validation before the atomic host write.
use super::*;
fn eligible(row: &Value) -> bool {
    row["type"] == "tomcat" && row.get("legacyReview").is_none_or(|v| v == false)
}

fn visible(doc: &Document) -> Vec<Value> {
    doc.rows
        .iter()
        .filter(|row| eligible(row))
        .cloned()
        .collect()
}

// The original quick editor compares against all host kinds. Only share
// the names, never the paths or SSL fields of a different project type.
fn other_names(doc: &Document) -> Vec<String> {
    doc.rows
        .iter()
        .filter(|row| row["type"] != "tomcat" && row.get("legacyReview").is_none_or(|v| v == false))
        .filter_map(|row| row["name"].as_str().map(str::to_owned))
        .collect()
}

fn merge(previous: &mut Value, next: Value) {
    if let Value::Object(fields) = next
        && let Some(object) = previous.as_object_mut()
    {
        for (key, value) in fields {
            if value.is_object()
                && let Some(old) = object.get_mut(&key)
                && old.is_object()
            {
                merge(old, value);
            } else {
                object.insert(key, value);
            }
        }
    }
}

impl Sites {
    pub fn tomcat_rows(&self) -> Result<(String, Vec<Value>, Vec<String>)> {
        let _guard = lock(&self.edit)?;
        let doc = self.read_for_preview()?;
        Ok((doc.revision.clone(), visible(&doc), other_names(&doc)))
    }

    pub fn position_tomcat(&self, revision: &str, site: u64, top: bool, index: u32) -> Result<()> {
        self.update(Some(revision), |doc| {
            let mut rows = visible(doc);
            let at = rows
                .iter()
                .position(|r| r["id"] == site)
                .ok_or_else(|| Error::new("conflict", "Tomcat site changed"))?;
            let mut row = rows.remove(at);
            row["isTop"] = json!(top);
            let pinned = rows.iter().filter(|r| r["isTop"] == true).count();
            let index = index as usize;
            if index > if top { pinned } else { rows.len() - pinned } {
                return Err(Error::new("conflict", "Tomcat order changed"));
            }
            rows.insert(if top { index } else { pinned + index }, row);
            for (target, value) in doc.rows.iter_mut().filter(|r| eligible(r)).zip(rows) {
                *target = value;
            }
            Ok(())
        })?;
        Ok(())
    }

    pub fn save_tomcat(
        &self,
        revision: &str,
        action: &str,
        mut row: Value,
        entitled: impl FnOnce() -> Result<bool>,
        check: impl FnOnce(Vec<Value>, Vec<String>) -> Result<()>,
    ) -> Result<(String, Option<String>)> {
        let mut staged = None;
        let saved = self.update((revision != "missing").then_some(revision), |doc| {
            let key = id(&row).ok_or_else(|| Error::new("site", "Invalid Tomcat site ID"))?;
            let index = doc
                .rows
                .iter()
                .position(|candidate| id(candidate).as_ref() == Some(&key));
            if action == "add" && index.is_none() {
                if doc.rows.len() > 2 && !entitled()? {
                    return Err(Error::new(
                        "license",
                        "A license is required for another site",
                    ));
                }
            } else if !matches!(action, "edit" | "del")
                || !index.is_some_and(|i| eligible(&doc.rows[i]))
            {
                return Err(Error::new(
                    "conflict",
                    "Tomcat site changed. Reload before saving.",
                ));
            }
            if let Some(i) = index
                && action == "del"
            {
                doc.rows.remove(i);
            } else {
                row["type"] = json!("tomcat");
                if row["projectPort"].is_null()
                    && let Some(fields) = row.as_object_mut()
                {
                    fields.remove("projectPort");
                }
                if row["useSSL"] == true && row["autoSSL"] == true {
                    let name = row["name"]
                        .as_str()
                        .ok_or_else(|| Error::new("site", "Missing hostname"))?
                        .trim()
                        .to_ascii_lowercase();
                    let previous = index
                        .and_then(|i| Site::from_row(&doc.rows[i]))
                        .filter(|s| s.draft.auto_ssl == Some(true));
                    let leaf = crate::certificates::leaf(
                        &self.directory,
                        &key,
                        &[name],
                        previous.as_ref().map(|s| &s.draft),
                        crate::certificates::LeafProfile::Tomcat,
                    )?;
                    row["ssl"] = json!({"cert":leaf.certificate,"key":leaf.key});
                    staged = leaf.staged;
                }
                if let Some(i) = index {
                    merge(&mut doc.rows[i], row);
                } else {
                    let at = doc
                        .rows
                        .iter()
                        .position(|candidate| candidate["isTop"] != true)
                        .unwrap_or(doc.rows.len());
                    doc.rows.insert(at, row);
                }
            }
            check(visible(doc), other_names(doc))
        })?;
        if let Some(dir) = staged {
            drop(dir.keep());
        }
        let warning = self.dns.refresh(self).err().map(|error| error.message);
        Ok((saved.revision, warning))
    }
}

impl Sites {
    // Only release a former automatic leaf after the replacement launch has
    // succeeded. A restored JVM may still need its original certificate.
    pub fn release_tomcat_leaf(
        &self,
        revision: &str,
        id: u64,
        name: &str,
        cert: &Path,
        key: &Path,
    ) -> Result<()> {
        let _guard = lock(&self.edit)?;
        let doc = self.read_for_preview()?;
        if doc.revision != revision
            || doc.rows.iter().any(|row| {
                let ssl = &row["ssl"];
                path(ssl, "cert") == cert || path(ssl, "key") == key
            })
        {
            return Ok(());
        }
        let Some(dir) = cert.parent() else {
            return Ok(());
        };
        let owned = self
            .directory
            .path
            .join("certificates/sites")
            .join(id.to_string());
        if dir.parent() != Some(owned.as_path())
            || !dir
                .file_name()
                .is_some_and(|v| v.to_string_lossy().starts_with("leaf-"))
            || cert != dir.join("site.crt")
            || key != dir.join("site.key")
            || dir.canonicalize()? != dir
        {
            return Ok(());
        }
        let Some(ca) = crate::certificates::authority(&self.directory)? else {
            return Ok(());
        };
        let label = serde_json::to_vec(&(ca.fingerprint, [name.trim().to_ascii_lowercase()]))
            .map_err(|e| Error::new("certificate", e))?;
        let Some(authority) = ca.certificate.to_str() else {
            return Ok(());
        };
        if crate::certificates::unchanged_leaf(dir, &label, authority) {
            let marker = dir.join("certificate.json");
            for file in [key, cert, &marker] {
                files::checked_private_file(file, &self.directory.path)?;
            }
            for file in [key, cert, &marker] {
                std::fs::remove_file(file)?;
            }
            // Leave unrelated files, shared CA and other generations intact.
            let _ = std::fs::remove_dir(dir);
        }
        Ok(())
    }
}
