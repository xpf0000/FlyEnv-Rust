//! Optional tap alongside Core. An installed rack may be reported for both
//! sources, even though only one currently owns its active keg.
use super::*;
use std::{
    fs::File,
    io::{BufReader, Read},
    os::unix::fs::OpenOptionsExt,
};

pub(super) fn catalog(spec: &CatalogSpec, reader: &Reader<'_>) -> Result<PackageCatalog> {
    let mut result = PackageCatalog::default();
    let official = spec
        .official_brew
        .ok_or_else(|| malformed("Missing tap declaration"))?;
    let tapped = match reader.read(&["tap"]) {
        Ok(list) if list.lines().any(|s| s.trim() == official.tap) => true,
        Ok(_) => {
            result.missing_tap = Some(official.tap.into());
            false
        }
        Err(error) => {
            // A failed tap check must neither hide Core nor invite a mutation.
            partial(error, &mut result)?;
            false
        }
    };
    let core = spec.package;
    let other = format!("{}/{core}", official.tap);
    let mut names = vec![format!("homebrew/core/{core}")];
    if tapped {
        names.push(other.clone());
    }
    let pattern = format!(r"/^({core}|{other})@[\d\.]+$/");
    match reader.read(&["search", "-q", "--formula", &pattern]) {
        Ok(output) => {
            for name in output.lines().map(str::trim) {
                if !allowed(name, spec) {
                    continue;
                }
                let qualified = if !name.contains('/') {
                    format!("homebrew/core/{name}")
                } else if tapped || name.starts_with("homebrew/core/") {
                    name.to_owned()
                } else {
                    continue;
                };
                if !names.contains(&qualified) {
                    names.push(qualified);
                    if names.len() > 64 {
                        return Err(malformed("Too many formulae for this module"));
                    }
                }
            }
        }
        Err(error) => partial(error, &mut result)?,
    }
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    // Cache only for this request, including across single-formula retries.
    let mut cellar = None;
    populate(spec, reader, &names, &mut result, |row, entry| {
        if row.installed.is_empty() {
            return Ok(());
        }
        if cellar.is_none() {
            cellar = Some(active_cellar(reader)?);
        }
        if let Some(Some(root)) = &cellar {
            let rack = rack_name(row);
            if let Some(tap) = entry["tap"].as_str()
                && entry["name"].as_str() == Some(rack)
                && let Some(owner) = conflicting_tap(root, rack, tap, row)
            {
                // The other formula may be missing from this response (untapped
                // or partial metadata). Keep the verified rack conflict in that
                // case too. Never pass an arbitrary receipt string to the UI.
                row.conflicting_formula = if owner == "homebrew/core" {
                    Some(rack.to_owned())
                } else if owner == official.tap {
                    Some(format!("{owner}/{rack}"))
                } else {
                    None
                };
                row.installed.clear();
                row.active = None;
            }
        }
        Ok(())
    })?;
    mark_conflicts(&mut result.rows);
    result.rows.sort_by_cached_key(|row| {
        std::cmp::Reverse(flyenv_platform::discovery::version_components(&row.version))
    });
    Ok(result)
}

pub(in crate::package_manager::catalog) fn active_cellar(
    reader: &Reader<'_>,
) -> Result<Option<PathBuf>> {
    match reader.read(&["--cellar"]) {
        Ok(output) => {
            let dir = Path::new(output.trim());
            Ok(if dir.is_absolute() && dir.is_dir() {
                dir.canonicalize().ok()
            } else {
                None
            })
        }
        Err(error) if matches!(error.code, "closing" | "managerTimeout") => Err(error),
        Err(_) => Ok(None),
    }
}

fn rack_name(row: &PackageRow) -> &str {
    row.name
        .rsplit_once('/')
        .map_or(row.name.as_str(), |(_, name)| name)
}

fn mark_conflicts(rows: &mut [PackageRow]) {
    for i in 0..rows.len() {
        let row = &rows[i];
        if row.installation_known
            && row.installed.is_empty()
            && let Some(other) = rows.iter().find(|other| {
                !other.installed.is_empty()
                    && other.name != row.name
                    && rack_name(other) == rack_name(row)
            })
        {
            rows[i].conflicting_formula = Some(other.name.clone());
        }
    }
}

fn opt_version(cellar: &Path, rack: &str) -> Option<String> {
    let target = cellar
        .parent()?
        .join("opt")
        .join(rack)
        .canonicalize()
        .ok()?;
    if target.parent()? != cellar.join(rack) {
        return None;
    }
    Some(target.file_name()?.to_str()?.to_owned())
}

fn receipt_tap(rack: &Path, version: &str) -> Option<String> {
    let version = version.trim();
    if matches!(version, "" | "." | "..") || version.contains('/') {
        return None;
    }
    // The trusted root was canonicalized above. Reject links at every level,
    // even if a receipt or keg is replaced while the catalog is loading.
    let file = File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW_ANY | libc::O_NONBLOCK)
        .open(rack.join(version).join("INSTALL_RECEIPT.json"))
        .ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let value: Value = serde_json::from_reader(BufReader::new(file.take(1024 * 1024))).ok()?;
    let tap = value["source"]["tap"].as_str()?.trim();
    (!tap.is_empty()).then(|| tap.to_owned())
}

fn conflicting_tap(cellar: &Path, rack: &str, tap: &str, row: &PackageRow) -> Option<String> {
    let active = row.active.clone().or_else(|| opt_version(cellar, rack));
    let versions = active
        .as_ref()
        .map_or(row.installed.as_slice(), std::slice::from_ref);
    let directory = cellar.join(rack);
    let mut conflict = None;
    for version in versions {
        if let Some(source) = receipt_tap(&directory, version) {
            if source == tap {
                return None;
            }
            conflict.get_or_insert(source);
        }
    }
    // Old Homebrew receipts without a source preserve the installed flag.
    // Upgrade and cleanup still require the separate, strict identity check.
    conflict
}
