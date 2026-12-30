use super::{
    Catalog, Item, Report, archive, disk::Scope, inspect, manifest::Manifest, market::MarketItem,
    retrieve, state,
};
use crate::{licensing::Authority, registry::ModuleRegistry, routes::parse};
use flyenv_shared::{Error, Result, lock};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, Weak},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct Install {
    artifact_url: String,
    sha256: String,
    api_version: u32,
    id: String,
    version: String,
    source: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Toggle {
    id: String,
    enabled: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Uninstall {
    id: String,
}
fn validate_package(dir: &Scope, package: &Path, item: &MarketItem) -> Result<(String, Manifest)> {
    let raw = dir.text(&package.join("plugin.json"), 1024 * 1024)?;
    let manifest = Manifest::parse(&raw, dir, package)?;
    if manifest.id != item.id
        || manifest.version != item.version
        || (item.api_version != 0 && item.api_version != u32::from(manifest.api_version))
    {
        return Err(conflict());
    }
    Ok((raw, manifest))
}
fn conflict() -> Error {
    Error::new(
        "plugin_identity",
        "Plugin installation changed or is not verified",
    )
}
fn active<'a>(report: &'a Report, id: &str) -> Result<&'a Item> {
    report
        .items
        .iter()
        .find(|item| {
            item.id == id
                && matches!(
                    item.eligibility,
                    "metadataVerified" | "capabilitiesUnverified"
                )
        })
        .ok_or_else(conflict)
}
fn bytes(state: &Value) -> Result<Vec<u8>> {
    serde_json::to_vec_pretty(state).map_err(|_| conflict())
}
fn relative(stage: &tempfile::TempDir) -> Result<PathBuf> {
    Ok(PathBuf::from(
        stage.path().file_name().ok_or_else(conflict)?,
    ))
}
fn require_license(license: &Authority) -> Result<()> {
    if license.active()? {
        Ok(())
    } else {
        Err(Error::new(
            "license",
            "An active license is required to install or update plugins",
        ))
    }
}

// Retire only an inactive package whose original installation token is
// still valid. Never infer ownership from an arbitrary directory name.
fn previous(dir: &Scope, report: &Report, state: &Value, id: &str) -> Result<Option<PathBuf>> {
    let record = &state["plugins"][id];
    let Some(version) = record["previousVersion"].as_str() else {
        return Ok(None);
    };
    let Some(token) = record["previousInstallToken"].as_str() else {
        return Ok(None);
    };
    let Some(row) = report
        .items
        .iter()
        .find(|r| r.id == id && r.version == version && r.eligibility == "inactiveVersion")
    else {
        return Ok(None);
    };
    let path = Path::new("plugins").join(id).join(version);
    if Path::new(&row.relative_path) != path {
        return Ok(None);
    }
    let raw = dir.text(&path.join("plugin.json"), 1024 * 1024)?;
    let secret = dir.install_secret(true)?;
    let expected = inspect::install_token(&secret, id, version, &raw);
    Ok((token == expected).then_some(path))
}

#[derive(Default)]
struct Moves(Vec<(PathBuf, PathBuf)>);
impl Moves {
    fn apply(&mut self, dir: &Scope, from: &Path, to: &Path) -> Result<()> {
        dir.move_package(from, to, false)?;
        self.0.push((from.into(), to.into()));
        Ok(())
    }
    fn undo(&mut self, dir: &Scope, original: Error) -> Error {
        while let Some((from, to)) = self.0.last() {
            if let Err(e) = dir.move_package(to, from, true) {
                return Error::new(
                    "plugin_recovery",
                    format!(
                        "{}; restoring plugin files failed: {}",
                        original.message, e.message
                    ),
                );
            }
            self.0.pop();
        }
        original
    }
    fn finish(self, stage: tempfile::TempDir, result: Result<bool>) -> Result<bool> {
        if let Err(mut error) = result {
            if !self.0.is_empty() {
                let path = stage.keep();
                error
                    .message
                    .push_str(&format!(" (recovery directory: {})", path.display()));
            }
            return Err(error);
        }
        result
    }
}
type Flight = std::sync::OnceLock<Result<bool>>;
#[derive(Default)]
pub(super) struct Operations {
    queue: Mutex<()>,
    flights: Mutex<std::collections::BTreeMap<String, Weak<Flight>>>,
}
impl Operations {
    fn run(&self, key: String, action: impl FnOnce() -> Result<bool>) -> Result<bool> {
        // Share identical in-flight requests. Different actions for the same
        // plugin must never inherit the result of an unrelated mutation.
        let flight = {
            let mut pending = lock(&self.flights)?;
            pending.retain(|_, v| v.strong_count() > 0);
            pending
                .get(&key)
                .and_then(Weak::upgrade)
                .unwrap_or_else(|| {
                    let current = Arc::new(Flight::new());
                    pending.insert(key.clone(), Arc::downgrade(&current));
                    current
                })
        };
        flight
            .get_or_init(|| {
                let _owner = lock(&self.queue)?;
                let result = flyenv_platform::command::check_active()
                    .map_err(Error::from)
                    .and_then(|_| action());
                // A late caller after a different mutation must not inherit a stale result.
                lock(&self.flights)?.remove(&key);
                result
            })
            .clone()
    }
}
impl Catalog {
    pub(crate) fn change(
        &self,
        registry: &ModuleRegistry,
        license: &Authority,
        method: &str,
        body: &str,
    ) -> Result<bool> {
        self.operations.run(
            format!("{method}:{}", parse::<Value>(body)?),
            || match method {
                "install" => {
                    let input: Install = parse(body)?;
                    require_license(license)?;
                    let item = self
                        .market(registry)?
                        .into_iter()
                        .find(|item| {
                            item.id == input.id
                                && item.version == input.version
                                && item.artifact_url == input.artifact_url
                                && item.sha256 == input.sha256
                                && item.api_version == input.api_version
                                && if item.official {
                                    input.source == "official"
                                } else {
                                    item.source == input.source
                                }
                        })
                        .ok_or_else(conflict)?;
                    if !item.compatible {
                        return Err(Error::new("plugin_api", "Unsupported plugin API"));
                    }
                    let data = retrieve::download(&item, None)?;
                    let stage = self.root.stage_install()?;
                    let unpack = stage.path().join("new");
                    std::fs::create_dir(&unpack)?;
                    let package = archive::extract(&data, &unpack)?;
                    drop(data);
                    let package = relative(&stage)?
                        .join(package.strip_prefix(stage.path()).map_err(|_| conflict())?);
                    require_license(license)?;
                    // Reject malformed upgrades before retiring the existing owner.
                    // The commit checks the staged package again under the transaction.
                    self.root
                        .inspect(|dir| validate_package(dir, &package, &item).map(drop))?;
                    self.runtime.replacing(&item.id, || {
                        self.commit_package(registry, stage, &package, &item)
                    })
                }
                "toggle" => {
                    let input: Toggle = parse(body)?;
                    if input.enabled {
                        return self.edit(registry, &input.id, Some(true));
                    }
                    self.withdraw(registry, &input.id, Some(false))
                }
                "uninstall" => {
                    let input: Uninstall = parse(body)?;
                    self.withdraw(registry, &input.id, None)
                }
                _ => Err(Error::new("method", method)),
            },
        )
    }
    fn withdraw(&self, registry: &ModuleRegistry, id: &str, enabled: Option<bool>) -> Result<bool> {
        // PluginManager checks its loaded state and installation before stop.
        // A stale desktop action must not retire a service after a failed scan.
        // Drop the disk lock before waiting for the worker. edit() checks again
        // under the commit transaction, even if the preflight succeeded.
        if self.root.desktop_installation() {
            self.root.transaction(|dir| {
                let report = inspect::scan(dir, registry)?;
                active(&report, id).map(drop)
            })?;
        }
        self.runtime
            .replacing(id, || self.edit(registry, id, enabled))
    }

    fn edit(&self, registry: &ModuleRegistry, id: &str, enabled: Option<bool>) -> Result<bool> {
        let stage = if enabled.is_none() {
            Some(self.root.stage()?)
        } else {
            None
        };
        let mut moves = Moves::default();
        let result = self.root.transaction(|dir| {
            let mut state = state::load(dir)?;
            let report = inspect::scan(dir, registry)?;
            let old = active(&report, id)?;
            if let Some(value) = enabled {
                state["plugins"][id]["enabled"] = json!(value);
                dir.publish_state(&bytes(&state)?)?;
            } else {
                let root = Path::new("plugins").join(id);
                let current = Path::new(&old.relative_path);
                if current != root && current != root.join(&old.version) {
                    return Err(conflict());
                }
                let base = relative(stage.as_ref().ok_or_else(conflict)?)?;
                let older = previous(dir, &report, &state, id)?;
                state["plugins"]
                    .as_object_mut()
                    .ok_or_else(conflict)?
                    .remove(id);
                // An unowned sibling may keep the directory alive after uninstall.
                // Remember its identity, never authorize replacing a sibling.
                if current != root {
                    if state.get("retainedRoots").is_none() {
                        state["retainedRoots"] = json!({});
                    }
                    state["retainedRoots"]
                        .as_object_mut()
                        .ok_or_else(conflict)?
                        .insert(id.to_owned(), json!(dir.directory_identity(&root)?));
                }
                let data = bytes(&state)?;
                let op = (|| -> Result<()> {
                    moves.apply(dir, current, &base.join("old"))?;
                    if let Some(older) = older {
                        moves.apply(dir, &older, &base.join("previous"))?;
                    }
                    dir.publish_state(&data)
                })();
                if let Err(error) = op {
                    return Err(moves.undo(dir, error));
                }
                if current != root {
                    dir.remove_empty_root(&root);
                }
            }
            Ok(true)
        });
        match stage {
            Some(stage) => moves.finish(stage, result),
            None => result,
        }
    }
    fn commit_package(
        &self,
        registry: &ModuleRegistry,
        stage: tempfile::TempDir,
        package: &Path,
        item: &MarketItem,
    ) -> Result<bool> {
        let backup = relative(&stage)?.join("old");
        let mut moves = Moves::default();
        let result = self.root.transaction(|dir| {
            let mut state = state::load(dir)?;
            let (raw,manifest)=validate_package(dir,package,item)?;
            let id = &manifest.id;
            let before = inspect::scan(dir, registry)?;
            let retained = state.get_mut("retainedRoots").and_then(Value::as_object_mut)
                .and_then(|roots| roots.remove(id));
            let old = &state["plugins"][id];
            let prior = if !old.is_null() {
                Some(active(&before, id)?)
            } else {
                None
            };
            if !item.official
                && !state["sources"]
                    .as_array()
                    .is_some_and(|urls| urls.iter().any(|url| url == &item.source))
            {
                return Err(conflict());
            }
            let root = Path::new("plugins").join(id);
            let target = root.join(&manifest.version);
            let exists = dir.exists(Path::new("plugins"))? && dir.exists(&root)?;
            if exists && prior.is_none() {
                if retained != Some(json!(dir.directory_identity(&root)?))
                    || dir.exists(&target)? || dir.exists(&root.join("plugin.json"))? {
                    return Err(Error::new("plugin_identity", "Plugin directory conflict. Move the existing directory aside before installing."));
                }
            } else if !exists && prior.is_some() {
                return Err(conflict());
            }
            let older = previous(dir, &before, &state, id)?;
            if let Some(row) = prior {
                let previous = root.join(&row.version);
                if Path::new(&row.relative_path) != previous
                    || (previous != target
                        && dir.exists(&target)?
                        && older.as_ref() != Some(&target))
                {
                    return Err(conflict());
                }
            }
            let existing = state["plugins"]
                .as_object()
                .ok_or_else(conflict)?
                .values()
                .any(|v| v["installToken"].is_string());
            let secret = dir.install_secret(existing)?;
            let token = inspect::install_token(&secret, id, &manifest.version, &raw);
            let mut record = old.as_object().cloned().unwrap_or_default();
            let upgrading = prior.is_some_and(|r| r.version != manifest.version);
            if upgrading {
                record.insert("previousVersion".into(), old["activeVersion"].clone());
                record.insert("previousInstallToken".into(), old["installToken"].clone());
            }
            record.insert("activeVersion".into(), json!(manifest.version));
            record.insert("enabled".into(), json!(old["enabled"] != false));
            record.insert(
                "source".into(),
                if item.official {
                    json!("official")
                } else {
                    json!(item.source)
                },
            );
            record.insert("installToken".into(), json!(token));
            state["plugins"][id] = Value::Object(record);
            let data = bytes(&state)?;
            dir.ensure_plugins()?;
            let mut source = package.to_owned();
            let mut destination = target.clone();
            if !exists {
                // Publish the id and version in one rename. A rejected first
                // install cannot leave an orphan that blocks state recovery.
                source = relative(&stage)?.join("publish");
                destination = root;
                std::fs::create_dir(stage.path().join("publish"))?;
                dir.move_package(package, &source.join(&manifest.version), false)?;
            }
            let write = (|| -> Result<()> {
                if upgrading {
                    if let Some(old) = older {
                        moves.apply(dir, &old, &backup)?;
                    }
                } else if prior.is_some() {
                    moves.apply(dir, &target, &backup)?;
                }
                moves.apply(dir, &source, &destination)?;
                let after = inspect::scan_with_state(dir, registry, Some(&state))?;
                if active(&after, id)?.relative_path != target.to_string_lossy() {
                    return Err(conflict());
                }
                dir.publish_state(&data)
            })();
            if let Err(error) = write {
                return Err(moves.undo(dir, error));
            }
            Ok(true)
        });
        moves.finish(stage, result)
    }
}

#[cfg(test)]
pub(super) mod tests;
