use super::*;
use flyenv_module_api::package_catalog::PackageRow;
use serde_json::Value;
use std::collections::BTreeSet;

// Homebrew can return owner/tap/formula. Keep that identity, restricting version
// discovery and every subsequent argv to the module's declared formula family.
fn allowed(name: &str, spec: &CatalogSpec) -> bool {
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
    let base = parts[parts.len() - 1];
    base == spec.package
        || (spec.brew_versioned
            && base
                .strip_prefix(spec.package)
                .and_then(|s| s.strip_prefix('@'))
                .is_some_and(|s| {
                    !s.is_empty()
                        && s.split('.').all(|part| {
                            !part.is_empty() && part.bytes().all(|c| c.is_ascii_digit())
                        })
                }))
}

fn info(reader: &Reader<'_>, names: &[&str], spec: &CatalogSpec) -> Result<Vec<PackageRow>> {
    let mut args = vec!["info", "--json", "--formula"];
    args.extend_from_slice(names);
    let data: Value =
        serde_json::from_str(&reader.read(&args)?).map_err(|e| Error::new("catalogFormat", e))?;
    let entries = data
        .as_array()
        .ok_or_else(|| malformed("Expected a Homebrew formula list"))?;
    let mut result = Vec::new();
    for value in entries {
        let name = value["full_name"]
            .as_str()
            .filter(|s| allowed(s, spec))
            .ok_or_else(|| malformed("Unexpected formula identity"))?;
        if !names.iter().any(|requested| {
            *requested == name
                || (!requested.contains('/') && name.rsplit('/').next() == Some(*requested))
        }) {
            return Err(malformed("Homebrew returned an unrequested formula"));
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
        result.push(PackageRow {
            name: name.into(),
            version: version.into(),
            installed,
            active,
            installation_known: true,
        });
    }
    Ok(result)
}

pub(super) fn catalog(spec: &CatalogSpec, reader: &Reader<'_>) -> Result<PackageCatalog> {
    let mut result = PackageCatalog::default();
    let mut names = BTreeSet::from([spec.package.to_owned()]);
    if spec.brew_versioned {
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
    if names.len() > 64 {
        return Err(malformed("Too many formulae for this module"));
    }
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    match info(reader, &names, spec) {
        Ok(rows) => result.rows = rows,
        Err(e) if names.len() > 1 => {
            partial(e, &mut result)?;
            for name in names {
                match info(reader, &[name], spec) {
                    Ok(rows) => result.rows.extend(rows),
                    Err(e) => partial(e, &mut result)?,
                }
            }
            if result.rows.is_empty() {
                return Err(Error::new("managerFailed", result.warnings.join("\n")));
            }
        }
        Err(e) => return Err(e),
    }
    result.rows.sort_by(|a, b| a.name.cmp(&b.name));
    result.rows.dedup_by(|a, b| a.name == b.name);
    Ok(result)
}
