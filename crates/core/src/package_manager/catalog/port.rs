use super::*;
use flyenv_module_api::package_catalog::{PackageRow, PortQuery};

fn matches_name(query: PortQuery, name: &str) -> bool {
    if let Some((_, accepts)) = query.family {
        return name.starts_with(|c: char| c.is_ascii_alphanumeric())
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_+.-".contains(&b))
            && accepts(name);
    }
    let Some(suffix) = name.strip_prefix(query.name) else {
        return false;
    };
    if query.exact {
        suffix.is_empty()
    } else if query.dotted_version {
        suffix
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
    } else {
        suffix.bytes().all(|b| b.is_ascii_digit())
    }
}

fn matches_category(required: &[&str], categories: &str) -> bool {
    required.is_empty()
        || categories
            .split_ascii_whitespace()
            .collect::<Vec<_>>()
            .windows(required.len())
            .any(|group| group == required)
}

pub(super) fn catalog(spec: &CatalogSpec, reader: &Reader<'_>) -> Result<PackageCatalog> {
    let query = spec.port_package.unwrap_or_else(|| spec.package.into());
    let suffix = if query.exact {
        ""
    } else if query.dotted_version {
        "[0-9.]+"
    } else {
        "[0-9]*"
    };
    let pattern = query.family.map_or_else(
        || format!("^{}{suffix}$", query.name),
        |(pattern, _)| pattern.into(),
    );
    let category: Vec<_> = query.category.split_ascii_whitespace().collect();
    let mut result = PackageCatalog::default();
    let search = reader.read(&["search", "--name", "--line", "--regex", &pattern])?;
    if search.trim() == format!("No match for {pattern} found") {
        return Ok(result);
    }
    for line in search.lines().filter(|s| !s.trim().is_empty()) {
        let fields: Vec<_> = line.splitn(4, '\t').collect();
        if fields.len() != 4 || fields[1].is_empty() {
            partial(malformed("Invalid MacPorts catalog row"), &mut result)?;
            continue;
        }
        if !matches_name(query, fields[0]) {
            partial(malformed("Unexpected MacPorts package name"), &mut result)?;
            continue;
        }
        if query
            .supports_version
            .is_some_and(|accept| !accept(fields[1]))
            || !matches_category(&category, fields[2])
            || !query.description.map_or_else(
                || fields[3].contains(spec.port_description),
                |accept| accept(fields[3]),
            )
        {
            continue;
        }
        let companions = spec
            .port_companions
            .map_or_else(Vec::new, |ports| ports(fields[0]));
        result.rows.push(PackageRow {
            name: fields[0].into(),
            version: fields[1].into(),
            installed: vec![],
            active: None,
            installation_known: false,
            trust_required: false,
            companions,
            conflicting_formula: None,
            port_install_option: query
                .install_option
                .and_then(|f| f(fields[0]))
                .map(str::to_owned),
        });
    }
    if result.rows.is_empty() {
        if !result.warnings.is_empty() {
            return Err(Error::new("catalogFormat", result.warnings.join("\n")));
        }
        return Ok(result);
    }
    if result.rows.len() > 64 {
        return Err(malformed("Too many ports for this module"));
    }
    if query.installed.is_some() || query.installed_release.is_some() {
        for row in &mut result.rows {
            row.installation_known = true;
            if query.installed.is_some_and(|probe| probe(&row.name))
                || query
                    .installed_release
                    .is_some_and(|probe| probe(&row.version))
            {
                row.installed.push(row.version.clone());
            }
        }
    } else if let Some(probe) = spec.port_version {
        let mut checked = std::collections::BTreeMap::new();
        for row in &mut result.rows {
            let version = checked.entry(row.name.clone()).or_insert_with(|| {
                let remaining = reader.deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    return Err(Error::new("managerTimeout", "Port version check timed out"));
                }
                probe(&row.name, remaining)
            });
            match version {
                Ok(value) => {
                    row.installation_known = true;
                    if value.as_deref() == Some(row.version.as_str()) {
                        row.installed.push(row.version.clone());
                        row.active = value.clone();
                    }
                }
                Err(error) if error.code == "closing" => {
                    return Err(Error::new("closing", &error.message));
                }
                Err(error) => {
                    let warning = format!("{}: {error}", row.name);
                    if !result.warnings.contains(&warning) {
                        result.warnings.push(warning);
                    }
                }
            }
        }
    } else {
        let mut args = vec!["installed"];
        args.extend(result.rows.iter().map(|r| r.name.as_str()));
        match reader.read(&args) {
            Ok(list) => match installed(&list, &mut result.rows) {
                Ok(()) => {
                    for row in &mut result.rows {
                        row.installation_known = true;
                    }
                }
                Err(e) => partial(e, &mut result)?,
            },
            Err(e) => partial(e, &mut result)?,
        }
    }
    result.rows.sort_by_cached_key(|r| {
        std::cmp::Reverse(flyenv_platform::discovery::version_components(&r.version))
    });
    Ok(result)
}

fn installed(output: &str, rows: &mut [PackageRow]) -> Result<()> {
    if output.trim() == "None of the specified ports are installed." {
        return Ok(());
    }
    let mut lines = output
        .lines()
        .filter(|s| !s.trim().is_empty())
        .map(str::trim);
    if lines.next() != Some("The following ports are currently installed:") {
        return Err(malformed("Invalid MacPorts installed list"));
    }
    for line in lines {
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields.len() < 2 || fields.len() > 3 || fields.get(2).is_some_and(|s| *s != "(active)") {
            return Err(malformed("Invalid installed port"));
        }
        let row = rows
            .iter_mut()
            .find(|r| r.name == fields[0])
            .ok_or_else(|| malformed("Unexpected installed port"))?;
        let version = fields[1]
            .strip_prefix('@')
            .filter(|v| !v.is_empty())
            .ok_or_else(|| malformed("Missing installed port version"))?;
        row.installed.push(version.to_owned());
        if fields.len() == 3 {
            row.active = Some(version.to_owned())
        }
    }
    Ok(())
}
