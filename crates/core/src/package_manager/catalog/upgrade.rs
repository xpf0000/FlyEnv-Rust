//! Read-only Homebrew upgrade evidence. The caller selects a trusted bin/brew.
//! Cleanup confirms only the selected rack. Upgrade confirms its dependency impact too.
mod impact;
mod inspect;
#[cfg(test)]
mod tests;

use super::{CatalogSpec, PackageSource, Reader, brew, installation, locate, malformed};
use flyenv_module_api::package_catalog::related::{Action, Change, Provider};
use flyenv_platform::command::{Cancellation, check_active};
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Identity {
    pub bin: PathBuf,
    pub prefix: PathBuf,
    pub cellar: PathBuf,
    pub arch: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkConflict {
    pub formula: String,
    pub version: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub identity: Identity,
    pub formula: String,
    pub tap: String,
    pub installed_versions: Vec<String>,
    pub available_version: String,
    pub kegs: Vec<PathBuf>,
    pub affected_racks: Vec<PathBuf>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub conflicts: Vec<LinkConflict>,
    pub pinned: bool,
    pub outdated: bool,
    pub eligible: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub fingerprint: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Failure {
    pub formula: String,
    pub error: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Catalog {
    pub rows: Vec<Snapshot>,
    pub failures: Vec<Failure>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Requested,
    InstalledOnly,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdatesRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub related_bin: Option<PathBuf>,
    pub manager_path: PathBuf,
    pub names: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ServiceTarget {
    pub module: String,
    pub bin: PathBuf,
    pub version: String,
    pub pid: u32,
    #[serde(serialize_with = "flyenv_shared::wire::serialize")]
    pub generation: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub preview_id: String,
    pub module: String,
    pub snapshot: Snapshot,
    pub targets: Vec<ServiceTarget>,
}

fn validate_manager(spec: &CatalogSpec, path: &Path) -> Result<()> {
    if !spec.supports(PackageSource::Brew) {
        return Err(Error::new(
            "unsupported_capability",
            "Homebrew is unavailable for this module",
        ));
    }
    if !path.is_absolute() || locate(PackageSource::Brew, false)?.as_deref() != Some(path) {
        return Err(Error::new(
            "catalogChanged",
            "Homebrew path changed. Refresh the catalog.",
        ));
    }
    Ok(())
}

fn require_provider(p: Option<&dyn Provider>) -> Result<&dyn Provider> {
    p.ok_or_else(|| {
        Error::new(
            "unsupported_capability",
            "Related packages are not registered",
        )
    })
}

pub fn updates(
    spec: &CatalogSpec,
    request: UpdatesRequest,
    provider: Option<&dyn Provider>,
) -> Result<Catalog> {
    validate_manager(spec, &request.manager_path)?;
    if let Some(bin) = &request.related_bin {
        if request.names.len() > 256 {
            return Err(Error::new("argument", "Too many related packages"));
        }
        require_provider(provider)?.check_names(bin, &request.names)?;
        return catalog(&request.manager_path, &request.names, Scope::InstalledOnly);
    }
    if request.names.len() > 64 || request.names.iter().any(|name| !brew::allowed(name, spec)) {
        return Err(Error::new(
            "argument",
            "Unexpected Homebrew formula for this module",
        ));
    }
    catalog(&request.manager_path, &request.names, Scope::Requested)
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Selection {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub related_bin: Option<PathBuf>,
    pub manager_path: PathBuf,
    pub name: String,
    pub version: String,
    pub fingerprint: String,
}

impl Selection {
    pub(crate) fn authorize(
        &self,
        provider: Option<&dyn Provider>,
        action: Action,
    ) -> Result<Option<Change>> {
        self.related_bin
            .as_ref()
            .map(|bin| {
                require_provider(provider)?.authorize(
                    bin,
                    &self.manager_path,
                    PackageSource::Brew,
                    &self.name,
                    action,
                )
            })
            .transpose()
    }
    pub(crate) fn verify(&self, spec: &CatalogSpec, approval: Option<&Change>) -> Result<Snapshot> {
        validate_manager(spec, &self.manager_path)?;
        if let Some(change) = approval {
            (change.check)()?;
        }
        if !spec.row_actions
            || match self.related_bin {
                Some(_) => approval.is_none(),
                None => !brew::allowed(&self.name, spec),
            }
        {
            return Err(Error::new(
                "unsupported_capability",
                "Unexpected Homebrew selection",
            ));
        }
        // The original validates only this formula for cleanup. Validate the
        // provider's stable version and the receipts in the same v2 query.
        let formula = formula_name(&self.name)?;
        let snapshot = read_one(
            &identify(&self.manager_path)?,
            &formula,
            // Regular rows display upstream stable. Related rows come
            // directly from the snapshot and include the formula revision.
            self.related_bin.is_none().then_some(self.version.as_str()),
        )?;
        if snapshot.fingerprint != self.fingerprint
            || (self.related_bin.is_some() && snapshot.available_version != self.version)
        {
            return Err(Error::new(
                "catalogChanged",
                "Refresh the Homebrew catalog and confirm again",
            ));
        }
        Ok(snapshot)
    }
}

fn component(value: &str) -> bool {
    !matches!(value, "" | "." | "..")
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.+-".contains(&b))
}

fn rack(value: &str) -> bool {
    // A missing dependency can be passed to brew as a short name.
    !value.starts_with('-')
        && match value.split_once('@') {
            Some((name, version)) => component(name) && component(version),
            None => component(value),
        }
}

pub(crate) fn formula_name(value: &str) -> Result<String> {
    let mut parts = value.rsplit('/');
    if !parts.next().is_some_and(rack)
        || value.starts_with('-')
        || parts.clone().count() > 2
        || !parts.all(component)
    {
        return Err(Error::new("argument", "Invalid Homebrew formula"));
    }
    Ok(if value.contains('/') {
        value.into()
    } else {
        format!("homebrew/core/{value}")
    })
}

fn identify(bin: &Path) -> Result<Identity> {
    if !bin.is_absolute() {
        return Err(Error::new(
            "argument",
            "Homebrew executable must be absolute",
        ));
    }
    let installation = installation::identify(bin)?;
    let arch = if cfg!(target_arch = "x86_64") || installation.prefix == Path::new("/usr/local") {
        "x86_64"
    } else {
        "arm64"
    };
    Ok(Identity {
        bin: bin.to_owned(),
        prefix: installation.prefix,
        cellar: installation.cellar,
        arch: arch.into(),
    })
}

fn fingerprint(value: &impl Serialize) -> Result<String> {
    let bytes = serde_json::to_vec(value).map_err(|e| Error::new("catalogFormat", e))?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

#[derive(Deserialize)]
struct Metadata {
    formulae: Vec<Value>,
}

fn query(bin: &Path, args: &[&str]) -> Result<Vec<Value>> {
    let raw = Reader {
        bin,
        deadline: Instant::now() + Duration::from_secs(120),
        notices: Default::default(),
    }
    .read(args)?;
    let data =
        serde_json::from_str::<Metadata>(&raw).map_err(|e| Error::new("catalogFormat", e))?;
    Ok(data.formulae)
}

fn installed(bin: &Path) -> Result<Vec<Value>> {
    query(bin, &["info", "--json=v2", "--installed", "--formula"])
}

fn read_one(identity: &Identity, formula: &str, stable: Option<&str>) -> Result<Snapshot> {
    let bin = &identity.bin;
    let cancel = Cancellation::current().unwrap_or_default();
    let network = crate::download::NetworkProfile::current();
    let (info, outdated) = std::thread::scope(|scope| -> Result<_> {
        let info = scope.spawn(|| {
            network.run(|| cancel.run(|| query(bin, &["info", "--json=v2", "--formula", formula])))
        });
        let outdated = query(bin, &["outdated", "--json=v2", "--formula", formula]);
        let items = info
            .join()
            .map_err(|_| Error::new("managerFailed", "Homebrew info query failed"))??;
        Ok((items, outdated?))
    })?;
    let [item] = info.as_slice() else {
        return Err(malformed(
            "Expected metadata for exactly one Homebrew formula",
        ));
    };
    if stable.is_some_and(|expected| item["versions"]["stable"].as_str() != Some(expected)) {
        return Err(Error::new("catalogChanged", "Homebrew version changed"));
    }
    inspect::formula(identity, formula, item, &outdated)
}

pub(crate) fn catalog(bin: &Path, names: &[String], scope: Scope) -> Result<Catalog> {
    let mut result = Catalog::default();
    if names.is_empty() {
        return Ok(result);
    }
    let identity = identify(bin)?;
    let filter = if scope == Scope::InstalledOnly {
        let mut known = BTreeSet::new();
        for item in installed(bin)? {
            if let Some(name) = item["full_name"].as_str()
                && let Ok(formula) = formula_name(name)
            {
                known.insert(formula);
            }
        }
        Some(known)
    } else {
        None
    };
    let mut seen = BTreeSet::new();
    for name in names {
        check_active().map_err(|e| Error::new("closing", e))?;
        if !seen.insert(name) {
            continue;
        }
        let formula = match formula_name(name) {
            Ok(formula) => formula,
            Err(error) => {
                result.failures.push(Failure {
                    formula: name.clone(),
                    error: error.to_string(),
                });
                continue;
            }
        };
        if filter.as_ref().is_some_and(|set| !set.contains(&formula)) {
            continue;
        }
        match read_one(&identity, &formula, None) {
            Ok(row) => result.rows.push(row),
            Err(error) if error.code == "closing" => return Err(error),
            Err(error) => result.failures.push(Failure {
                formula,
                error: error.to_string(),
            }),
        }
    }
    Ok(result)
}

#[cfg(test)]
fn current(bin: &Path, name: &str) -> Result<Snapshot> {
    let formula = formula_name(name)?;
    read_one(&identify(bin)?, &formula, None)
}

/// Manual cleanup is also valid for pinned, disabled and up-to-date formulae.
#[cfg(test)]
pub(crate) fn snapshot(bin: &Path, name: &str) -> Result<Snapshot> {
    require_multiple(current(bin, name)?)
}

pub(crate) fn require_multiple(row: Snapshot) -> Result<Snapshot> {
    if row.reason.as_deref() == Some("identity") || row.kegs.len() < 2 {
        return Err(Error::new(
            "catalogChanged",
            "Cannot confirm multiple Homebrew kegs",
        ));
    }
    Ok(row)
}

#[cfg(test)]
pub(crate) fn inspect_upgrade(bin: &Path, name: &str) -> Result<Snapshot> {
    with_impact(current(bin, name)?)
}

pub(crate) fn with_impact(mut row: Snapshot) -> Result<Snapshot> {
    let bin = &row.identity.bin.clone();
    if !row.eligible {
        return Err(Error::new(
            "catalogChanged",
            "Homebrew formula is not eligible for upgrade",
        ));
    }
    impact::verify(&mut row, installed(bin)?, |missing| {
        let mut args = vec!["info", "--json=v2", "--formula"];
        args.extend(missing.iter().map(String::as_str));
        query(bin, &args)
    })?;
    Ok(row)
}
