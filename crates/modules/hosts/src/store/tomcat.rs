//! The shared host document owns IDs, revision checks and certificate staging.
//! Tomcat performs its own deployment validation before the atomic host write.
use super::*;
mod ports;
fn eligible(row: &Value) -> bool {
    row["type"] == "tomcat" && row.get("legacyReview").is_none_or(|v| v == false)
}

// A missing file is not a failed permission check. Never take an
// inaccessible private key as permission to replace an existing pair.
fn missing_pair(row: &Value) -> bool {
    eligible(row)
        && row["useSSL"] == true
        && row["autoSSL"] == true
        && ["cert", "key"].iter().any(|key| {
            let Some(name) = row["ssl"][*key].as_str().filter(|name| !name.is_empty()) else {
                return true;
            };
            let path = Path::new(name);
            path.is_absolute() && matches!(path.try_exists(), Ok(false))
        })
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

pub struct TomcatListing {
    pub rows: Vec<Value>,
    pub other_names: Vec<String>,
    pub has_sites: bool,
}

fn listing(doc: &Document) -> TomcatListing {
    TomcatListing {
        rows: visible(doc),
        other_names: other_names(doc),
        // Export includes registrations still awaiting review. Keep them out
        // of both the Tomcat editor and its name/entitlement calculations.
        has_sites: !doc.rows.is_empty(),
    }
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
    pub fn tomcat_rows(&self) -> Result<(String, TomcatListing)> {
        let _guard = lock(&self.edit)?;
        let doc = self.read_for_preview()?;
        Ok((doc.revision.clone(), listing(&doc)))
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

    fn issue_tomcat(
        &self,
        row: &mut Value,
        old: Option<&Value>,
    ) -> Result<Option<tempfile::TempDir>> {
        let key = id(row)
            .filter(|s| s.parse::<u64>().is_ok())
            .ok_or_else(|| Error::new("site", "Invalid Tomcat site ID"))?;
        let name = row["name"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        if !valid_name(&name) || name.starts_with("*.") || name.ends_with('.') {
            return Err(Error::new("site", "Invalid Tomcat hostname"));
        }
        let previous = old
            .and_then(Site::from_row)
            .filter(|s| s.draft.auto_ssl == Some(true))
            .map(|mut site| {
                site.draft.name = site.draft.name.trim().to_ascii_lowercase();
                site.draft.alias.clear();
                site
            });
        let leaf = crate::certificates::leaf(
            &self.directory,
            &key,
            &[name],
            previous.as_ref().map(|s| &s.draft),
            crate::certificates::LeafProfile::Tomcat,
        )?;
        // Startup and sibling repairs mutate the original registration.
        // Preserve extension fields in its SSL object just as on explicit edit.
        merge(row, json!({"ssl":{"cert":leaf.certificate,"key":leaf.key}}));
        Ok(leaf.staged)
    }

    fn repair_tomcat_pairs(
        &self,
        doc: &mut Document,
        staged: &mut Vec<tempfile::TempDir>,
    ) -> Result<Option<u64>> {
        let mut first = None;
        for row in doc.rows.iter_mut().filter(|row| missing_pair(row)) {
            if let Some(leaf) = self.issue_tomcat(row, None)? {
                // All automatic pairs share one root. Keep the first repaired
                // owner's ID rather than using the row currently being edited.
                if first.is_none() {
                    first = row["id"].as_u64();
                }
                staged.push(leaf);
            }
        }
        Ok(first)
    }

    /// Only a committed repair from a real deployment can be claimed by an
    /// interactive start. A preview, a rollback or a status poll has no intent.
    pub fn deploy_tomcat(
        &self,
        check: impl FnOnce(Vec<Value>) -> Result<()>,
    ) -> Result<Option<(String, u64)>> {
        let (revision, TomcatListing { rows, .. }) = self.tomcat_rows()?;
        if !rows.iter().any(missing_pair) {
            check(rows)?;
            return Ok(None);
        }
        let mut staged = Vec::new();
        let mut repaired = None;
        let saved = self.update(Some(&revision), |doc| {
            repaired = self.repair_tomcat_pairs(doc, &mut staged)?;
            check(visible(doc))
        })?;
        for dir in staged {
            drop(dir.keep());
        }
        Ok(repaired.map(|id| (saved.revision, id)))
    }

    pub fn save_tomcat(
        &self,
        revision: &str,
        action: &str,
        mut row: Value,
        entitled: impl FnOnce() -> Result<bool>,
        validate: impl FnOnce(&[&str]) -> Result<()>,
        check: impl FnOnce(TomcatListing) -> Result<()>,
    ) -> Result<(String, Option<String>, bool, Option<u64>)> {
        let mut staged = Vec::new();
        let mut issued = false;
        let mut repaired = None;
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
                // cloneTomcatSiteHost keeps every existing port field, although the
                // native form only edits the two Tomcat fields. The stored row
                // remains authoritative for extensions not exposed by the form.
                if let Some(mut ports) = index
                    .map(|i| &doc.rows[i]["port"])
                    .filter(|p| p.is_object())
                    .cloned()
                {
                    merge(&mut ports, row["port"].take());
                    row["port"] = ports;
                }
                if doc.rows.iter().any(|other| ports::conflict(other, &row)) {
                    return Err(Error::new(
                        "samePort",
                        concat!(
                            "A site with the same domain and listening port already exists. ",
                            "Use a different port to add another site with the same domain."
                        ),
                    ));
                }
                // Site.ts compares the edited hostname with *other* Tomcat
                // names before touching SSL. Stay inside this revision's lock.
                let names: Vec<_> = doc
                    .rows
                    .iter()
                    .enumerate()
                    .filter(|(i, other)| index != Some(*i) && eligible(other))
                    .filter_map(|(_, other)| other["name"].as_str())
                    .collect();
                validate(&names)?;
                row["type"] = json!("tomcat");
                if row["projectPort"].is_null()
                    && let Some(fields) = row.as_object_mut()
                {
                    fields.remove("projectPort");
                }
                if row["useSSL"] == true && row["autoSSL"] == true {
                    let leaf = self.issue_tomcat(&mut row, index.map(|i| &doc.rows[i]))?;
                    issued = leaf.is_some();
                    staged.extend(leaf);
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
            repaired = self.repair_tomcat_pairs(doc, &mut staged)?;
            check(listing(doc))
        })?;
        for dir in staged {
            drop(dir.keep());
        }
        let warning = self.dns.refresh(self).err().map(|error| error.message);
        Ok((saved.revision, warning, issued, repaired))
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub fn trust_tomcat(&self, revision: &str, id: u64) -> Result<()> {
        crate::certificates::trust::ensure(
            self,
            revision,
            &id.to_string(),
            crate::certificates::LeafProfile::Tomcat,
        )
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
        self.release_leaf(revision, &id.to_string(), cert, key, |dir| {
            let Some(ca) = crate::certificates::authority(&self.directory)? else {
                return Ok(false);
            };
            let label = serde_json::to_vec(&(ca.fingerprint, [name.trim().to_ascii_lowercase()]))
                .map_err(|e| Error::new("certificate", e))?;
            Ok(ca.certificate.to_str().is_some_and(|authority| {
                crate::certificates::unchanged_leaf(dir, &label, authority)
            }))
        })
    }
}
