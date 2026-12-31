#[cfg(target_os = "macos")]
pub(super) mod sources;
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
    if matches!(
        spec.brew_lookup,
        BrewLookup::IndependentVersions
            | BrewLookup::VersionedSearch
            | BrewLookup::VersionedFamilies(_)
    ) && parts.len() != 1
    {
        return false;
    }
    let base = parts[parts.len() - 1];
    let matches = |family: &str| {
        base == family
            || (matches!(
                spec.brew_lookup,
                BrewLookup::Versioned
                    | BrewLookup::TappedVersions { .. }
                    | BrewLookup::VersionedSearch
                    | BrewLookup::VersionedFamilies(_)
                    | BrewLookup::IndependentVersions
                    | BrewLookup::CoreAndTap
            ) && base
                .strip_prefix(family)
                .and_then(|s| s.strip_prefix('@'))
                .is_some_and(|s| {
                    s.split('.')
                        .all(|part| !part.is_empty() && part.bytes().all(|c| c.is_ascii_digit()))
                }))
    };
    if let BrewLookup::VersionedFamilies(families) = spec.brew_lookup {
        return families.iter().any(|family| matches(family));
    }
    if spec.brew_lookup == BrewLookup::CoreAndTap {
        return match name.rsplit_once('/') {
            None | Some(("homebrew/core", _)) => matches(spec.package),
            Some((tap, _)) => spec.official_brew.is_some_and(|official| {
                tap == official.tap && official.families.iter().any(|family| matches(family))
            }),
        };
    }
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

pub(super) fn repairable(name: &str, spec: &CatalogSpec) -> bool {
    spec.row_actions
        && spec.official_brew.is_some_and(|official| {
            name.rsplit_once('/')
                .is_some_and(|(tap, _)| tap == official.tap)
        })
        && allowed(name, spec)
}

fn refused_formula<'a>(line: &'a str, spec: &CatalogSpec, requested: &[&str]) -> Option<&'a str> {
    let (formula, refused_tap) = line
        .strip_prefix("Error: Refusing to load formula ")?
        .split_once(" from untrusted tap ")?;
    let (tap, short) = formula.rsplit_once('/')?;
    // Direct lookups retain their existing unqualified query. Homebrew must
    // identify the exact qualified formula before we can offer a repair.
    (refused_tap.strip_suffix('.') == Some(tap)
        && (requested.contains(&formula)
            || (matches!(
                spec.brew_lookup,
                BrewLookup::Direct | BrewLookup::DirectWithTap
            ) && requested.contains(&short)))
        && repairable(formula, spec))
    .then_some(formula)
}

fn trust_refusal<'a>(
    error: &'a Error,
    reader: &Reader<'_>,
    spec: &CatalogSpec,
    requested: &[&str],
    result: &mut PackageCatalog,
) -> Option<&'a str> {
    if error.code != "managerFailed" {
        return None;
    }
    // Reader prefixes the first stderr line with the executed command and status.
    let (_, stderr) = error
        .message
        .strip_prefix(reader.bin.to_str()?)?
        .strip_prefix(" info (")?
        .split_once("): ")?;
    let formula = stderr
        .lines()
        .find_map(|line| refused_formula(line, spec, requested))?;
    let tap = spec.official_brew?.tap;
    let mut lines = stderr.lines().peekable();
    while let Some(line) = lines.next() {
        if let Some(refused) = refused_formula(line, spec, requested) {
            let advice =
                format!("Run `brew trust --formula {refused}` or `brew trust {tap}` to trust it.");
            if lines.peek() == Some(&advice.as_str()) {
                lines.next();
            }
        } else if !line.is_empty() && !result.warnings.iter().any(|warning| warning == line) {
            result.warnings.push(line.to_owned());
        }
    }
    Some(formula)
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
    if (spec.official_brew.is_some()
        || matches!(
            spec.brew_lookup,
            BrewLookup::ExactSearch
                | BrewLookup::VersionedSearch
                | BrewLookup::VersionedFamilies(_)
        ))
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
        trust_required: false,
        companions: Vec::new(),
        conflicting_formula: None,
        port_install_option: None,
    })
}

fn info<'a>(
    reader: &Reader<'_>,
    names: &[&'a str],
    spec: &CatalogSpec,
    result: &mut PackageCatalog,
    supplied: &mut BTreeSet<&'a str>,
    inspect: &mut impl FnMut(&mut PackageRow, &Value) -> Result<()>,
) -> Result<()> {
    let dual = spec.brew_lookup == BrewLookup::CoreAndTap;
    let mut args = vec!["info"];
    if dual {
        args.extend_from_slice(names);
        args.extend(["--json", "--formula"]);
    } else {
        args.extend(["--json", "--formula"]);
        args.extend_from_slice(names);
    }
    let data: Value =
        serde_json::from_str(&reader.read(&args)?).map_err(|e| Error::new("catalogFormat", e))?;
    let entries = data
        .as_array()
        .ok_or_else(|| malformed("Expected a Homebrew formula list"))?;
    let mut seen = BTreeSet::new();
    for entry in entries {
        match parse_row(entry, spec) {
            Ok(mut row) => {
                let matches: Vec<_> = names
                    .iter()
                    .copied()
                    .filter(|name| matches(name, &row.name, entry))
                    .collect();
                if matches.is_empty() {
                    partial(malformed("Unrequested Homebrew formula"), result)?;
                } else if !dual && !seen.insert(row.name.clone()) {
                    partial(malformed("Duplicate Homebrew formula identity"), result)?;
                } else {
                    supplied.extend(matches);
                    if !result.rows.iter().any(|r| r.name == row.name) {
                        inspect(&mut row, entry)?;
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
    #[cfg(target_os = "macos")]
    if spec.brew_lookup == BrewLookup::CoreAndTap {
        return sources::catalog(spec, reader);
    }
    let result = tap(spec, reader)?;
    formulae(spec, reader, result)
}

pub(super) fn tap(spec: &CatalogSpec, reader: &Reader<'_>) -> Result<PackageCatalog> {
    let mut result = PackageCatalog::default();
    if let Some(official) = spec.official_brew {
        let tapped = reader.read(&["tap"]);
        if matches!(spec.brew_lookup, BrewLookup::TappedVersions { .. }) {
            match tapped {
                Ok(taps) if !taps.lines().any(|s| s.trim() == official.tap) => {
                    result.missing_tap = Some(official.tap.into());
                }
                Err(err) => partial(err, &mut result)?,
                _ => {}
            }
        } else if !tapped?.lines().any(|tap| tap.trim() == official.tap) {
            return Err(Error::new("tapMissing", official.tap));
        }
    }
    Ok(result)
}

pub(super) fn formulae(
    spec: &CatalogSpec,
    reader: &Reader<'_>,
    mut result: PackageCatalog,
) -> Result<PackageCatalog> {
    let mut names = BTreeSet::new();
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
    } else if matches!(
        spec.brew_lookup,
        BrewLookup::ExactSearch | BrewLookup::VersionedSearch | BrewLookup::VersionedFamilies(_)
    ) {
        let pattern = if spec.brew_lookup == BrewLookup::ExactSearch {
            format!("/^{}$/", spec.package)
        } else if let BrewLookup::VersionedFamilies(families) = spec.brew_lookup {
            format!("/^({})(@[0-9.]+)?$/", families.join("|"))
        } else {
            format!("/^{}(@[0-9.]+)?$/", spec.package)
        };
        let search = reader.read(&["search", "-q", "--formula", &pattern])?;
        for name in search.split_whitespace() {
            if spec.brew_lookup == BrewLookup::ExactSearch && name != spec.package {
                return Err(malformed("Unexpected exact Homebrew search result"));
            }
            if spec.brew_lookup != BrewLookup::ExactSearch && !allowed(name, spec) {
                return Err(malformed("Unexpected Homebrew search result"));
            }
            names.insert(name.to_owned());
        }
        if names.is_empty() {
            return Ok(result);
        }
    } else {
        names.insert(spec.package.to_owned());
        if matches!(
            spec.brew_lookup,
            BrewLookup::Versioned
                | BrewLookup::IndependentVersions
                | BrewLookup::TappedVersions { .. }
        ) {
            let pattern = if matches!(spec.brew_lookup, BrewLookup::TappedVersions { .. }) {
                format!(r"/^({})@[\d\.]+$/", spec.package.replace('/', r"\/"))
            } else {
                format!("/^{}@[0-9.]+$/", spec.package)
            };
            match reader.read(&["search", "-q", "--formula", &pattern]) {
                Ok(search) => {
                    for name in search.lines().map(str::trim).filter(|s| !s.is_empty()) {
                        if !allowed(name, spec) {
                            let err = malformed("Unexpected Homebrew search result");
                            if !matches!(spec.brew_lookup, BrewLookup::TappedVersions { .. }) {
                                return Err(err);
                            }
                            // The base formula is independent of this optional
                            // search. Never pass an unrelated tap to brew info.
                            partial(err, &mut result)?;
                            continue;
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
    populate(spec, reader, &names, &mut result, |_, _| Ok(()))?;
    result.rows.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(result)
}

fn populate(
    spec: &CatalogSpec,
    reader: &Reader<'_>,
    names: &[&str],
    result: &mut PackageCatalog,
    mut inspect: impl FnMut(&mut PackageRow, &Value) -> Result<()>,
) -> Result<()> {
    let mut supplied = BTreeSet::new();
    let mut single_error = None;
    // A confirmed missing optional tap remains actionable even if all Core
    // metadata failed. Keep the diagnostics. Cancellation still goes through partial.
    let offer_tap = result.missing_tap.is_some();
    if let Err(e) = info(reader, names, spec, result, &mut supplied, &mut inspect) {
        if trust_refusal(&e, reader, spec, names, result).is_some() {
            single_error = Some(e);
        } else {
            if names.len() == 1 && !offer_tap {
                return Err(e);
            }
            partial(e, result)?;
        }
    }
    // A successful subprocess may omit only some requested names. Preserve its
    // verified rows, and retry only the missing names from a multi-name query.
    let missing: Vec<_> = names
        .iter()
        .copied()
        .filter(|name| !supplied.contains(name))
        .collect();
    for name in missing {
        let error = if names.len() == 1 {
            single_error.take()
        } else {
            info(reader, &[name], spec, result, &mut supplied, &mut inspect).err()
        };
        if let Some(error) = error {
            if let Some(formula) = trust_refusal(&error, reader, spec, &[name], result) {
                // Discovery proves only the name. An empty version cannot
                // authorize installation or removal.
                result.rows.push(PackageRow {
                    name: formula.into(),
                    version: String::new(),
                    installed: Vec::new(),
                    active: None,
                    installation_known: false,
                    trust_required: true,
                    companions: Vec::new(),
                    conflicting_formula: None,
                    port_install_option: None,
                });
                continue;
            }
            partial(error, result)?;
        }
        if !supplied.contains(name) {
            partial(
                Error::new(
                    "catalogFormat",
                    format!("Missing Homebrew metadata for {name}"),
                ),
                result,
            )?;
        }
    }
    if result.rows.is_empty() && !offer_tap {
        return Err(Error::new("catalogFormat", result.warnings.join("\n")));
    }
    Ok(())
}

#[cfg(all(test, target_os = "macos"))]
mod tests;
