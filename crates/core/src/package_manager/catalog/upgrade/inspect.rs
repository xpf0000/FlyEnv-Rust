use super::{Identity, Snapshot, component, fingerprint, formula_name, malformed, rack};
use flyenv_shared::{Error, Result};
use serde_json::Value;
use std::{fs::File, os::unix::fs::OpenOptionsExt, path::Path};

pub(super) fn text<'a>(item: &'a Value, key: &str) -> Result<&'a str> {
    item[key]
        .as_str()
        .ok_or_else(|| Error::new("catalogFormat", format!("Invalid Homebrew {key}")))
}

pub(super) fn flag(item: &Value, key: &str) -> Result<Option<bool>> {
    item.get(key)
        .map(|value| {
            value
                .as_bool()
                .ok_or_else(|| malformed("Invalid Homebrew status"))
        })
        .transpose()
}

pub(super) fn versions(item: &Value) -> Result<Vec<String>> {
    let mut versions = item["installed"]
        .as_array()
        .ok_or_else(|| malformed("Missing installed Homebrew versions"))?
        .iter()
        .map(|keg| text(keg, "version").map(String::from))
        .collect::<Result<Vec<_>>>()?;
    versions.sort_unstable();
    Ok(versions)
}

// A bad receipt invalidates the identity of this row. It must not discard
// other formulae or make an ineligible multi-keg rack available for cleanup.
pub(super) fn receipt(keg: &Path) -> Option<Value> {
    if keg.canonicalize().ok()? != keg || !keg.is_dir() {
        return None;
    }
    let file = File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(keg.join("INSTALL_RECEIPT.json"))
        .ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    serde_json::from_reader(std::io::BufReader::new(file)).ok()
}

pub(super) fn matches_receipt(value: &Value, tap: &str, identity: &Identity) -> bool {
    value["source"]["tap"].as_str() == Some(tap)
        && (value["arch"].is_null() || value["arch"].as_str() == Some(identity.arch.as_str()))
}

pub(super) fn formula(
    identity: &Identity,
    requested: &str,
    item: &Value,
    outdated_items: &[Value],
) -> Result<Snapshot> {
    let name = text(item, "name")?;
    if !rack(name) {
        return Err(malformed("Invalid formula rack"));
    }
    let formula = formula_name(text(item, "full_name")?)?;
    if formula != requested {
        return Err(malformed("Homebrew resolved a different formula"));
    }
    let tap = text(item, "tap")?;
    let stable = item["versions"]["stable"].as_str().unwrap_or_default();
    let revision = item
        .get("revision")
        .map(|v| {
            v.as_u64()
                .ok_or_else(|| malformed("Invalid Homebrew revision"))
        })
        .transpose()?
        .unwrap_or_default();
    let available_version = if revision == 0 {
        stable.to_owned()
    } else {
        format!("{stable}_{revision}")
    };
    let installed_versions = versions(item)?;
    let directory = identity.cellar.join(name);
    let mut verified = !installed_versions.is_empty()
        && !stable.is_empty()
        && formula == format!("{tap}/{name}")
        && installed_versions.windows(2).all(|pair| pair[0] != pair[1]);
    let mut kegs = vec![];
    let mut receipts = vec![];
    for version in &installed_versions {
        if !component(version) {
            verified = false;
            continue;
        }
        let keg = directory.join(version);
        let Some(value) = receipt(&keg) else {
            verified = false;
            continue;
        };
        verified &= matches_receipt(&value, tap, identity);
        receipts.push(value);
        kegs.push(keg);
    }
    let mut listed = false;
    for entry in outdated_items {
        let label = text(entry, "name")?;
        listed |= label == name || formula_name(label)? == formula;
    }
    let outdated = flag(item, "outdated")? != Some(false) && listed
        // Brew also reports an unlinked current keg as outdated.
        && !installed_versions.contains(&available_version);
    let pinned = flag(item, "pinned")?.unwrap_or(false);
    let disabled = flag(item, "disabled")?.unwrap_or(false);
    let reason = if !verified {
        Some("identity")
    } else if pinned {
        Some("pinned")
    } else if disabled {
        Some("disabled")
    } else if !outdated {
        Some("latest")
    } else {
        None
    };
    let mut row = Snapshot {
        identity: identity.clone(),
        formula,
        tap: tap.to_owned(),
        installed_versions,
        available_version,
        kegs,
        affected_racks: vec![directory],
        conflicts: vec![],
        pinned,
        outdated,
        eligible: reason.is_none(),
        reason: reason.map(String::from),
        fingerprint: String::new(),
    };
    row.fingerprint = fingerprint(&(&row, receipts))?;
    Ok(row)
}
