use super::*;
use flyenv_module_api::package_catalog::{BrewLookup, PackageRow};
use serde_json::Value;
use std::collections::BTreeSet;

// Homebrew can return owner/tap/formula. Keep that identity, restricting version
// discovery and every subsequent argv to the module's declared formula family.
pub(super) fn allowed(name: &str, spec: &CatalogSpec) -> bool {
    let parts: Vec<_> = name.split('/').collect();
    if !matches!(parts.len(), 1 | 3)
        || parts.iter().any(|p| {
            p.is_empty()
                || p.len() > 128
                || !p.starts_with(|c: char| c.is_ascii_alphanumeric())
                || !p
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"@+_.-".contains(&c))
        })
    {
        return false;
    }
    if spec.brew_lookup == BrewLookup::ExactSearch {
        return name == spec.package;
    }
    let base = parts[parts.len() - 1];
    let matches = |family: &str| {
        base == family
            || (spec.brew_lookup == BrewLookup::Versioned
                && base
                    .strip_prefix(family)
                    .and_then(|s| s.strip_prefix('@'))
                    .is_some_and(|s| {
                        s.split('.').all(|part| {
                            !part.is_empty() && part.bytes().all(|c| c.is_ascii_digit())
                        })
                    }))
    };
    if let Some(official) = spec.official_brew {
        (spec.brew_lookup != BrewLookup::Versioned && name == spec.package)
            || name
                .rsplit_once('/')
                .is_some_and(|(tap, _)| tap == official.tap)
                && official.families.iter().any(|family| matches(family))
    } else {
        matches(spec.package)
    }
}

fn matches(requested: &str, canonical: &str, entry: &Value) -> bool {
    let (tap, name) = canonical
        .rsplit_once('/')
        .unwrap_or((entry["tap"].as_str().unwrap_or("homebrew/core"), canonical));
    let (wanted_tap, wanted) = requested.rsplit_once('/').unwrap_or((tap, requested));
    if wanted_tap != tap {
        return false;
    }
    wanted == name
        || entry["aliases"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .any(|alias| alias.rsplit_once('/').unwrap_or((tap, alias)) == (tap, wanted))
}

fn parse_row(value: &Value, spec: &CatalogSpec) -> Result<PackageRow> {
    let name = value["full_name"]
        .as_str()
        .filter(|s| allowed(s, spec))
        .ok_or_else(|| malformed("Unexpected formula identity"))?;
    if (spec.official_brew.is_some() || spec.brew_lookup == BrewLookup::ExactSearch)
        && spec.brew_lookup != BrewLookup::Versioned
        && let Some(tap) = value["tap"].as_str()
        && name
            .rsplit_once('/')
            .map_or("homebrew/core", |(prefix, _)| prefix)
            != tap
    {
        return Err(malformed("Unexpected formula tap"));
    }
    let version = value["versions"]["stable"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| malformed("Missing stable version"))?;
    let installed = value["installed"]
        .as_array()
        .ok_or_else(|| malformed("Invalid installed formula list"))?
        .iter()
        .map(|v| {
            v["version"]
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| malformed("Invalid installed version"))
        })
        .collect::<Result<Vec<_>>>()?;
    let active = match &value["linked_keg"] {
        Value::Null => None,
        Value::String(version) if version.is_empty() => None,
        Value::String(version) => Some(version.clone()),
        _ => return Err(malformed("Invalid linked keg")),
    };
    Ok(PackageRow {
        name: name.into(),
        version: version.into(),
        installed,
        active,
        installation_known: true,
        companions: Vec::new(),
    })
}

fn info<'a>(
    reader: &Reader<'_>,
    names: &[&'a str],
    spec: &CatalogSpec,
    result: &mut PackageCatalog,
    supplied: &mut BTreeSet<&'a str>,
) -> Result<()> {
    let mut args = vec!["info", "--json", "--formula"];
    args.extend_from_slice(names);
    let data: Value =
        serde_json::from_str(&reader.read(&args)?).map_err(|e| Error::new("catalogFormat", e))?;
    let entries = data
        .as_array()
        .ok_or_else(|| malformed("Expected a Homebrew formula list"))?;
    let mut seen = BTreeSet::new();
    for entry in entries {
        match parse_row(entry, spec) {
            Ok(row) => {
                let matches: Vec<_> = names
                    .iter()
                    .copied()
                    .filter(|name| matches(name, &row.name, entry))
                    .collect();
                if matches.is_empty() {
                    partial(malformed("Unrequested Homebrew formula"), result)?;
                } else if !seen.insert(row.name.clone()) {
                    partial(malformed("Duplicate Homebrew formula identity"), result)?;
                } else {
                    supplied.extend(matches);
                    if !result.rows.iter().any(|r| r.name == row.name) {
                        result.rows.push(row);
                    }
                }
            }
            Err(e) => partial(e, result)?,
        }
    }
    Ok(())
}

pub(super) fn catalog(spec: &CatalogSpec, reader: &Reader<'_>) -> Result<PackageCatalog> {
    let mut result = PackageCatalog::default();
    let mut names = BTreeSet::new();
    if let Some(official) = spec.official_brew
        && !reader
            .read(&["tap"])?
            .lines()
            .any(|tap| tap.trim() == official.tap)
    {
        return Err(Error::new("tapMissing", official.tap));
    }
    if let Some(official) = spec
        .official_brew
        .filter(|_| spec.brew_lookup == BrewLookup::Versioned)
    {
        let pattern = format!("/({})(@[0-9.]+)?$/", official.families.join("|"));
        let search = reader.read(&["search", "-q", "--formula", &pattern])?;
        names.extend(
            search
                .split_whitespace()
                .filter(|name| allowed(name, spec))
                .map(str::to_owned),
        );
        if names.is_empty() {
            return Ok(result);
        }
    } else if spec.brew_lookup == BrewLookup::ExactSearch {
        let pattern = format!("/^{}$/", spec.package);
        let search = reader.read(&["search", "-q", "--formula", &pattern])?;
        for name in search.split_whitespace() {
            if name != spec.package {
                return Err(malformed("Unexpected exact Homebrew search result"));
            }
            names.insert(name.to_owned());
        }
        if names.is_empty() {
            return Ok(result);
        }
    } else {
        names.insert(spec.package.to_owned());
        if spec.brew_lookup == BrewLookup::Versioned {
            let pattern = format!("/^{}@[0-9.]+$/", spec.package);
            match reader.read(&["search", "-q", "--formula", &pattern]) {
                Ok(search) => {
                    for name in search.lines().map(str::trim).filter(|s| !s.is_empty()) {
                        if !allowed(name, spec) {
                            return Err(malformed("Unexpected Homebrew search result"));
                        }
                        names.insert(name.to_owned());
                    }
                }
                Err(e) => partial(e, &mut result)?,
            }
        }
    }
    if names.len() > 64 {
        return Err(malformed("Too many formulae for this module"));
    }
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    let mut supplied = BTreeSet::new();
    if let Err(e) = info(reader, &names, spec, &mut result, &mut supplied) {
        if names.len() == 1 || (spec.official_brew.is_some() && e.message.contains("untrusted tap"))
        {
            return Err(e);
        }
        partial(e, &mut result)?;
    }
    // A successful subprocess may omit only some requested names. Preserve its
    // verified rows, and retry only the missing names from a multi-name query.
    let missing: Vec<_> = names
        .iter()
        .copied()
        .filter(|name| !supplied.contains(name))
        .collect();
    for name in missing {
        if names.len() > 1
            && let Err(e) = info(reader, &[name], spec, &mut result, &mut supplied)
        {
            partial(e, &mut result)?;
        }
        if !supplied.contains(name) {
            partial(
                Error::new(
                    "catalogFormat",
                    format!("Missing Homebrew metadata for {name}"),
                ),
                &mut result,
            )?;
        }
    }
    if result.rows.is_empty() {
        return Err(Error::new("catalogFormat", result.warnings.join("\n")));
    }
    result.rows.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(result)
}
