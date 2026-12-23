//! Upgrade may rebuild installed dependents. Traverse forward only through
//! changing dependencies, so a current shared library cannot connect services.
use super::{
    LinkConflict, Snapshot, component, fingerprint, formula_name,
    inspect::{flag, matches_receipt, receipt, text, versions},
    malformed, rack,
};
use flyenv_shared::{Error, Result};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

fn incomplete() -> Error {
    malformed("Cannot verify Homebrew dependency impact")
}

struct Node {
    raw: Value,
    aliases: Vec<String>,
    dependencies: Vec<String>,
    installed: bool,
    outdated: bool,
}
type Graph = BTreeMap<String, Node>;

fn names(metadata: &Value, keys: &[&str]) -> Result<Vec<String>> {
    let mut result = Vec::new();
    for key in keys {
        if let Some(values) = metadata.get(key) {
            for value in values.as_array().ok_or_else(incomplete)? {
                let name = value
                    .as_str()
                    .and_then(|s| s.rsplit('/').next())
                    .filter(|s| rack(s))
                    .ok_or_else(incomplete)?;
                result.push(name.to_owned());
            }
        }
    }
    Ok(result)
}

fn extend(graph: &mut Graph, metadata: Vec<Value>) -> Result<()> {
    for item in metadata {
        let name = text(&item, "name")?.to_owned();
        if !rack(&name) {
            return Err(incomplete());
        }
        text(&item, "full_name")?;
        if let Some(existing) = graph.get(&name) {
            if existing.raw != item {
                return Err(incomplete());
            }
            continue;
        }
        let node = Node {
            aliases: names(&item, &["aliases", "oldnames"])?,
            dependencies: names(
                &item,
                &[
                    "dependencies",
                    "build_dependencies",
                    "recommended_dependencies",
                ],
            )?,
            installed: !item["installed"]
                .as_array()
                .ok_or_else(incomplete)?
                .is_empty(),
            outdated: flag(&item, "outdated")?.unwrap_or(false),
            raw: item,
        };
        graph.insert(name, node);
    }
    Ok(())
}

// Rebuild edges after each info query. A missing short name may resolve to
// an alias or old name, changing both forward and reverse links.
fn connected<'a>(graph: &'a Graph, selected: &'a str) -> Result<BTreeSet<&'a str>> {
    let mut aliases = BTreeMap::new();
    for (name, node) in graph {
        for alias in &node.aliases {
            if !graph.contains_key(alias) {
                let known = aliases.entry(alias.as_str()).or_insert(Some(name.as_str()));
                if *known != Some(name.as_str()) {
                    *known = None;
                }
            }
        }
    }
    let mut edges: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (name, node) in graph {
        for dep in &node.dependencies {
            let actual = match aliases.get(dep.as_str()) {
                Some(value) => value.ok_or_else(incomplete)?,
                None => dep.as_str(),
            };
            if node.installed {
                edges.entry(actual).or_default().push(name);
            }
            if graph.get(actual).is_none_or(|n| n.outdated || !n.installed) {
                edges.entry(name).or_default().push(actual);
            }
        }
    }
    let mut changed = BTreeSet::new();
    let mut pending = vec![selected];
    while let Some(name) = pending.pop() {
        if changed.insert(name)
            && let Some(neighbors) = edges.get(name)
        {
            pending.extend(neighbors.iter().copied());
        }
    }
    Ok(changed)
}

// Match Homebrew FormulaInstaller.check_conflicts for the selected formula.
// An opt link alone is normal for keg-only installs and does not imply a conflict.
fn linked_conflicts(row: &Snapshot, target: &Value, graph: &Graph) -> Result<Vec<LinkConflict>> {
    let selected = text(target, "name")?;
    // Upgrade preserves the current opt keg's linked state.
    let opt = row.identity.prefix.join("opt").join(selected);
    if target["linked_keg"].is_null()
        && (flag(target, "keg_only")? == Some(true)
            || (opt.try_exists()? && row.kegs.contains(&opt.canonicalize()?)))
    {
        return Ok(vec![]);
    }
    let mut conflicts = vec![];
    let Some(declared) = target.get("conflicts_with") else {
        return Ok(conflicts);
    };
    let mut seen = BTreeSet::new();
    for entry in declared.as_array().ok_or_else(incomplete)? {
        let label = entry.as_str().ok_or_else(incomplete)?;
        let expected = formula_name(label)?;
        let name = expected.rsplit('/').next().ok_or_else(incomplete)?;
        if name == selected || !seen.insert(name.to_owned()) {
            continue;
        }
        let Some(other) = graph.get(name) else {
            continue;
        };
        let prefix = &row.identity.prefix;
        let linked = prefix.join("var/homebrew/linked").join(name);
        let opt = prefix.join("opt").join(name);
        if !linked.try_exists()? || !opt.try_exists()? {
            continue;
        }
        let formula = formula_name(text(&other.raw, "full_name")?)?;
        let tap = text(&other.raw, "tap")?;
        let version = text(&other.raw, "linked_keg")?;
        let keg = row.identity.cellar.join(name).join(version);
        if !component(version)
            || !other.installed
            || !versions(&other.raw)?.iter().any(|v| v == version)
            || formula != expected
            || formula != format!("{tap}/{name}")
            || !receipt(&keg).is_some_and(|value| matches_receipt(&value, tap, &row.identity))
            || linked.canonicalize()? != keg
            || opt.canonicalize()? != keg
        {
            return Err(Error::new(
                "catalogChanged",
                "Cannot verify conflicting Homebrew links",
            ));
        }
        conflicts.push(LinkConflict {
            formula,
            version: version.into(),
        });
    }
    Ok(conflicts)
}

pub(super) fn verify(
    row: &mut Snapshot,
    installed: Vec<Value>,
    mut fetch: impl FnMut(&BTreeSet<String>) -> Result<Vec<Value>>,
) -> Result<()> {
    let mut graph = Graph::new();
    extend(&mut graph, installed)?;
    let selected = row.formula.rsplit('/').next().ok_or_else(incomplete)?;
    let target = graph.get(selected).ok_or_else(incomplete)?;
    if !target.installed
        || formula_name(text(&target.raw, "full_name")?)? != row.formula
        || text(&target.raw, "tap")? != row.tap
        || versions(&target.raw)? != row.installed_versions
    {
        return Err(Error::new(
            "catalogChanged",
            "Cannot confirm the selected Homebrew installation",
        ));
    }
    row.conflicts = linked_conflicts(row, &target.raw, &graph)?;
    for depth in 0..=12 {
        let changed = connected(&graph, selected)?;
        let missing: BTreeSet<_> = changed
            .iter()
            .copied()
            .filter(|name| !graph.contains_key(*name))
            .map(String::from)
            .collect();
        if missing.is_empty() {
            let metadata = changed
                .iter()
                .map(|name| graph.get(*name).map(|n| &n.raw).ok_or_else(incomplete))
                .collect::<Result<Vec<_>>>()?;
            row.fingerprint = fingerprint(&(&row.fingerprint, metadata, &row.conflicts))?;
            let mut affected = changed;
            for conflict in &row.conflicts {
                affected.insert(conflict.formula.rsplit('/').next().ok_or_else(incomplete)?);
            }
            row.affected_racks = affected
                .into_iter()
                .map(|name| row.identity.cellar.join(name))
                .collect();
            return Ok(());
        }
        // Match the original bound: only test graph size before another query.
        let before = graph.len();
        if depth >= 12 || before > 1000 {
            return Err(incomplete());
        }
        extend(&mut graph, fetch(&missing)?)?;
        if graph.len() == before {
            return Err(incomplete());
        }
    }
    Err(incomplete())
}
