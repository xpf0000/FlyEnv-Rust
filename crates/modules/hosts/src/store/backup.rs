//! Host/Index.vue #700. A native save dialog grants the JSON destination.
//! Only the three original, domain-derived companion names are considered.
//! Actual executable files never move between the two installations.
use super::{id, is_web_site, legacy::LegacySiteBackup, valid_name, vhost::Engine};
use flyenv_core::files;
use flyenv_shared::{Error, Result};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, io::Write, path::Path};

const KINDS: [&str; 3] = ["apache", "nginx", "rewrite"];
pub const MAX_SITE_BACKUP: usize = 5 * 1024 * 1024;
const SNAPSHOT: &str = "flyenvBackupVersion";

fn check_size(text: &str) -> Result<()> {
    if text.len() > MAX_SITE_BACKUP {
        return Err(Error::new(
            "legacySitesLimit",
            "The site backup exceeds the 5 MiB JSON limit",
        ));
    }
    Ok(())
}

fn filename(row: &Value, kind: &str) -> Option<String> {
    let name = row["name"].as_str()?;
    let filename = format!("{name}.{kind}.conf");
    (id(row).is_some()
        && is_web_site(row)
        && !name.starts_with('*')
        && valid_name(name)
        && filename.len() <= 255)
        .then_some(filename)
}

fn duplicates(rows: &[Value]) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    rows.iter()
        .filter_map(|row| {
            let name = row["name"].as_str()?.to_ascii_lowercase();
            (!seen.insert(name.clone())).then_some(name)
        })
        .collect()
}

fn content<'a>(row: &'a Value, kind: &str) -> Option<&'a str> {
    row["flyenvSavedVhost"][kind]
        .as_str()
        .or_else(|| row["flyenvArchivedVhost"][kind].as_str())
        .or_else(|| {
            if kind == "rewrite" {
                row["nginx"]["rewrite"].as_str().filter(|v| !v.is_empty())
            } else {
                row["flyenvVhost"][kind].as_str()
            }
        })
}

fn write_new(parent: &Path, name: &str, text: &str) -> Result<()> {
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    temp.write_all(text.as_bytes())?;
    temp.as_file().sync_all()?;
    temp.persist_noclobber(parent.join(name))
        .map_err(|e| e.error)?;
    Ok(())
}

/// Called with a registry snapshot from the Hosts provider, never frontend text.
/// The primary is already committed if a companion cannot be created.
pub fn export_site_backup(root: &Path, destination: &Path, source: &str) -> Result<usize> {
    check_size(source)?;
    let mut rows: Vec<Value> = serde_json::from_str(source).map_err(|e| Error::new("sites", e))?;
    // An absent override is as meaningful as an embedded one. A later export
    // may use a directory with files belonging to a different site ID.
    for row in &mut rows {
        if is_web_site(row) && row.is_object() {
            row[SNAPSHOT] = Value::from(1);
        }
    }
    let snapshot = serde_json::to_string(&rows).map_err(|e| Error::new("sites", e))?;
    check_size(&snapshot)?;
    let repeated = duplicates(&rows);
    let parent = destination
        .parent()
        .ok_or_else(|| Error::new("path", "Missing backup folder"))?
        .canonicalize()?;
    let dest = parent.join(
        destination
            .file_name()
            .ok_or_else(|| Error::new("path", "Missing backup name"))?,
    );
    files::export_config(&dest, root, &snapshot)?;
    let mut skipped = 0;
    for row in rows.iter().filter(|r| is_web_site(r)) {
        for kind in KINDS {
            let Some(text) = content(row, kind) else {
                continue;
            };
            let Some(name) = filename(row, kind) else {
                skipped += 1;
                continue;
            };
            if repeated.contains(
                &row["name"]
                    .as_str()
                    .unwrap_or_default()
                    .to_ascii_lowercase(),
            ) || write_new(&parent, &name, text).is_err()
            {
                skipped += 1;
            }
        }
    }
    Ok(skipped)
}

impl LegacySiteBackup {
    /// Include absent files and files that cannot be bound unambiguously in
    /// the preview digest. Apply re-reads everything before merging by ID.
    pub fn read_companions(
        &mut self,
        path: &Path,
        read: impl Fn(&Path) -> Result<String>,
    ) -> Result<()> {
        let parent = path
            .parent()
            .ok_or_else(|| Error::new("path", "Missing backup folder"))?
            .canonicalize()?;
        let repeated = duplicates(&self.rows);
        let mut digest = Sha256::new();
        digest.update(self.digest.as_bytes());
        let mut bytes = 0u64;
        for row in &mut self.rows {
            let complete = row.as_object_mut().is_some_and(|map| {
                map.remove("flyenvAmbiguousVhost");
                map.remove(SNAPSHOT).is_some_and(|value| value == 1)
            });
            for kind in KINDS {
                let Some(name) = filename(row, kind) else {
                    continue;
                };
                let companion = parent.join(&name);
                if complete {
                    // Only report drift for a companion this ID actually
                    // exported. Never follow or import a leftover. Re-check
                    // warnings when applying a preview, too.
                    let Some(embedded) = content(row, kind) else {
                        continue;
                    };
                    let differs = match companion.symlink_metadata() {
                        Ok(meta) => {
                            !meta.is_file()
                                || meta.len() != embedded.len() as u64
                                || read(&companion).as_deref().ok() != Some(embedded)
                        }
                        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
                    };
                    digest.update([u8::from(differs)]);
                    if differs {
                        row["flyenvAmbiguousVhost"] = Value::Bool(true);
                    }
                    continue;
                }
                digest.update(name.as_bytes());
                if !companion.is_symlink() && !companion.try_exists()? {
                    digest.update([0]);
                    continue;
                }
                if repeated.contains(
                    &row["name"]
                        .as_str()
                        .unwrap_or_default()
                        .to_ascii_lowercase(),
                ) {
                    digest.update([1]);
                    row["flyenvAmbiguousVhost"] = Value::Bool(true);
                    continue;
                }
                let text = read(&companion)?;
                bytes += text.len() as u64;
                if bytes > files::MAX_CONFIG {
                    return Err(Error::new("size", "Site companion files exceed 8 MiB"));
                }
                digest.update([2]);
                digest.update(Sha256::digest(text.as_bytes()));
                // An ID-bound value in JSON wins over stale, same-name files.
                if let Some(embedded) = content(row, kind) {
                    if embedded != text {
                        row["flyenvAmbiguousVhost"] = Value::Bool(true);
                    }
                    continue;
                }
                match kind {
                    "rewrite" if row["nginx"].is_object() => {
                        row["nginx"]["rewrite"] = Value::String(text)
                    }
                    "nginx" | "apache" if Engine::accepts(kind, &text) => {
                        if row["flyenvVhost"].is_null() || row["flyenvVhost"].is_object() {
                            row["flyenvVhost"][kind] = Value::String(text);
                        }
                    }
                    _ if row["flyenvArchivedVhost"].is_null()
                        || row["flyenvArchivedVhost"].is_object() =>
                    {
                        row["flyenvArchivedVhost"][kind] = Value::String(text);
                    }
                    _ => {}
                }
            }
        }
        self.digest = format!("{:x}", digest.finalize());
        Ok(())
    }
}
