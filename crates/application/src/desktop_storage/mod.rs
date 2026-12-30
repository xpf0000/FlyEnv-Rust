//! One-time conversion of the original renderer's production stores. The
//! desktop owns the job synchronously, before services and screens can
//! initialize empty lists. The Chromium files are never opened for writing.
mod keys;
mod reader;
mod targets;
#[cfg(test)]
mod tests;
mod writer;

use flyenv_core::files::{DeferredDefaults, windows::Revision};
use flyenv_module_api::module::ModuleManifest;
use flyenv_shared::{Result, managed::ManagedDirectory};
use reader::Store;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

#[cfg(target_os = "macos")]
pub(super) fn site_startup_required(root: &Path) -> bool {
    flyenv_hosts::bind_desktop_registry(
        root,
        crate::legacy_site_backup::rows,
        flyenv_nginx::desktop_vhosts,
    );
    flyenv_hosts::site_startup_required(root)
}

const DIR: &str = "desktop-storage";
const FILE: &str = "state.json";
const FORMAT: u32 = 1;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum Outcome {
    Imported,
    Existing,
    Preserved,
    Expired,
    Failed,
}
#[derive(Serialize, Deserialize, Clone, Copy, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum Source {
    #[default]
    New,
    Missing,
    Complete,
    Busy,
    Retry,
    Partial,
}
impl Source {
    fn done(self) -> bool {
        matches!(self, Self::Missing | Self::Complete)
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Report {
    version: u32,
    indexed_db: Source,
    local_storage: Source,
    items: BTreeMap<String, Outcome>,
}
impl Report {
    fn finished(&self) -> bool {
        self.indexed_db.done() && self.local_storage.done()
    }
    fn save(&self, dir: &Path, revision: &mut Option<Revision>) -> Result<()> {
        let data = json!(self);
        *revision = Some(if let Some(before) = revision.as_ref() {
            writer::update(dir, FILE, &data, before)?
        } else {
            if writer::create(dir, FILE, &data)? != Outcome::Imported {
                return Err(writer::conflict());
            }
            let (stored, stamp) = writer::read(dir, FILE)?.ok_or_else(writer::conflict)?;
            if stored != data {
                return Err(writer::conflict());
            }
            stamp
        });
        Ok(())
    }
    fn processed(&self, key: &str) -> bool {
        self.items.get(key).is_some_and(|v| *v != Outcome::Failed)
    }
}

/// One renderer key may fan out to several independently owned Native
/// files. Checkpoint each destination so a failed sibling cannot reapply
/// notes or settings removed by the user between two starts.
struct Progress<'a> {
    dir: &'a Path,
    report: &'a mut Report,
    revision: &'a mut Option<Revision>,
}
impl Progress<'_> {
    fn step(&mut self, key: &str, write: impl FnOnce() -> Result<Outcome>) -> Result<Outcome> {
        if self.report.processed(key) {
            return Ok(self.report.items[key]);
        }
        let status = write().unwrap_or(Outcome::Failed);
        self.report.items.insert(key.to_owned(), status);
        self.report.save(self.dir, self.revision)?;
        Ok(status)
    }
}

#[derive(Default)]
pub(super) struct Readiness {
    _reservation: Option<DeferredDefaults>,
}

impl Readiness {
    fn from_report(root: &Path, report: &Report, modules: &[ModuleManifest]) -> Self {
        let source = if report.indexed_db == Source::Missing {
            report.local_storage
        } else {
            report.indexed_db
        };
        if source.done() {
            return Self::default();
        }
        let root = root.canonicalize().unwrap_or_else(|_| root.to_owned());
        let mut blocked = BTreeSet::new();
        for module in modules {
            let flag = module.type_flag;
            let key = if flag == "startup-group" {
                "flyenv-startup-groups".to_owned()
            } else if module.capabilities.contains(&"projectServices")
                && !matches!(flag, "php" | "php-fpm")
            {
                format!("flyenv-{flag}-projects")
            } else {
                continue;
            };
            if source != Source::Partial && !report.processed(&key)
                || report.items.get(&key) == Some(&Outcome::Failed)
            {
                let name = if flag == "startup-group" {
                    "flyenv-startup-groups.json"
                } else {
                    "projects.json"
                };
                blocked.insert(root.join(flag).join(name));
            }
        }
        let reason = if source == Source::Busy {
            reader::busy()
        } else {
            reader::invalid()
        };
        Self {
            _reservation: (!blocked.is_empty()).then(|| DeferredDefaults::reserve(blocked, reason)),
        }
    }
}

/// Match main/index.ts. A development or embedded root is never a source.
/// The Windows privilege broker stays bound to its approved Native root.
pub(super) fn first_open(root: &Path, modules: &[ModuleManifest]) -> Readiness {
    use flyenv_platform::paths;
    if !paths::is_desktop_profile(root) {
        return Readiness::default();
    }
    // A Windows installed desktop uses a protected local root even when
    // the separate roaming source is inaccessible. Keep its lists pending.
    let result = paths::desktop_profile()
        .map_err(|_| reader::invalid())
        .and_then(|source| run(root, source, modules));
    match result {
        Ok(status) => status,
        Err(e) => {
            // Never include a path, key payload or a parser's diagnostic here.
            tracing::warn!("FlyEnv browser data conversion deferred ({})", e.code);
            let source = if e.code == "inUse" {
                Source::Busy
            } else {
                Source::Retry
            };
            Readiness::from_report(
                root,
                &Report {
                    indexed_db: source,
                    ..Default::default()
                },
                modules,
            )
        }
    }
}

fn run(root: &Path, source: &Path, modules: &[ModuleManifest]) -> Result<Readiness> {
    if !source.is_absolute() || source.is_symlink() || root.is_symlink() {
        return Err(reader::invalid());
    }
    let dir = root.join(DIR);
    if dir.is_symlink() {
        return Err(reader::invalid());
    }
    // A bad path for one store must not suppress a valid sibling.
    if !dir.try_exists()?
        && matches!(reader::directory(source, Store::Indexed), Ok(None))
        && matches!(reader::directory(source, Store::Local), Ok(None))
    {
        return Ok(Readiness::default());
    }
    if root.try_exists()? {
        reader::canonical(root)?;
    }
    let lease = ManagedDirectory::open(root, DIR)?;
    let dir = lease.path.as_path();
    let root = dir.parent().ok_or_else(reader::invalid)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if dir.metadata()?.permissions().mode() & 0o777 != 0o700 {
            std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
        }
    }
    let (mut report, mut revision) = if let Some((data, revision)) = writer::read(dir, FILE)? {
        let report: Report = serde_json::from_value(data).map_err(|_| reader::invalid())?;
        if report.version != FORMAT {
            return Err(reader::invalid());
        }
        if report.finished() {
            lease.mark_initialized()?;
            return Ok(Readiness::default());
        }
        (report, Some(revision))
    } else {
        (
            Report {
                version: FORMAT,
                ..Default::default()
            },
            None,
        )
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| reader::invalid())?
        .as_secs_f64()
        .round();
    let target = targets::Targets { root, dir, modules };
    for store in [Store::Indexed, Store::Local] {
        let indexed = store == Store::Indexed;
        let previous = if indexed {
            report.indexed_db
        } else {
            report.local_storage
        };
        if previous.done() {
            continue;
        }
        let result = reader::directory(source, store)
            .and_then(|db| db.map(|p| reader::snapshot(&p, store)).transpose());
        let status = match result {
            Ok(None) if previous == Source::New => Source::Missing,
            Ok(None) => Source::Retry,
            Err(e) if e.code == "storageInUse" => Source::Busy,
            Err(_) => Source::Retry,
            Ok(Some(None)) if indexed && previous != Source::Partial => {
                // A LevelDB for the origin can belong solely to other
                // databases. Revisit fallback keys skipped while it was busy.
                if report.local_storage == Source::Complete {
                    report.local_storage = Source::New;
                }
                Source::Missing
            }
            Ok(Some(None)) => Source::Retry,
            Ok(Some(Some(mut rows))) => {
                let mut failed = false;
                let fallback = report.indexed_db == Source::Missing;
                if indexed || fallback {
                    failed |= target.stage_llama(
                        &mut rows,
                        indexed,
                        now,
                        &mut Progress {
                            dir,
                            report: &mut report,
                            revision: &mut revision,
                        },
                    )?;
                }
                for (name, raw) in rows {
                    let encoding = if indexed {
                        keys::indexed(&name)
                    } else {
                        keys::local(&name)
                    };
                    let Some(encoding) = encoding else {
                        continue;
                    };
                    let key = if let Some(key) = name.strip_prefix(keys::FALLBACK) {
                        if !fallback {
                            continue;
                        }
                        key
                    } else {
                        &name
                    };
                    if report.processed(key) {
                        continue;
                    }
                    let outcome =
                        match raw.and_then(|value| keys::unpack(value, encoding, !indexed, now)) {
                            Ok(Some(data)) => target
                                .apply(
                                    key,
                                    &data,
                                    &mut Progress {
                                        dir,
                                        report: &mut report,
                                        revision: &mut revision,
                                    },
                                )
                                .unwrap_or(Outcome::Failed),
                            Ok(None) => Outcome::Expired,
                            Err(_) => Outcome::Failed,
                        };
                    failed |= outcome == Outcome::Failed;
                    report.items.insert(key.to_owned(), outcome);
                    report.save(dir, &mut revision)?;
                }
                if failed {
                    Source::Partial
                } else {
                    Source::Complete
                }
            }
        };
        if indexed {
            report.indexed_db = status;
        } else {
            report.local_storage = status;
        }
        report.save(dir, &mut revision)?;
    }
    lease.mark_initialized()?;
    Ok(Readiness::from_report(root, &report, modules))
}
