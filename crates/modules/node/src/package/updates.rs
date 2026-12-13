//! Own a check for one open project drawer. Only suggestions from its latest
//! successful check can be applied. No project lock is held across HTTP.
use super::{ProjectPackage, document, ranges, registry};
use crate::NodeModule;
use flyenv_core::{files, language_projects::LanguageProject};
use flyenv_module_api::module::ModuleOperation;
use flyenv_shared::{Error, Result, lock};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Check {
    id: String,
    session: u64,
    revision: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Release {
    id: String,
    session: u64,
}

#[derive(Deserialize, Serialize, Clone, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Change {
    name: String,
    is_dev: bool,
    latest: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Save {
    id: String,
    session: u64,
    revision: String,
    changes: Vec<Change>,
    confirmed: bool,
}

#[derive(Serialize)]
struct Saved {
    package: ProjectPackage,
    remaining: Vec<Change>,
}

#[derive(Default)]
struct Drawer {
    session: u64,
    checking: Option<Arc<AtomicBool>>,
    last: Option<Receipt>,
}

struct Receipt {
    revision: String,
    cwd: Option<PathBuf>,
    changes: Vec<Change>,
}

#[derive(Default)]
pub(crate) struct Updates(Mutex<BTreeMap<String, Drawer>>);

fn conflict() -> Error {
    Error::new(
        "conflict",
        "The project or package.json changed. Reload before updating.",
    )
}

fn busy() -> Error {
    Error::new("busy", "A package check is in progress")
}

impl Updates {
    fn release(&self, args: Release) -> Result<bool> {
        let mut open = lock(&self.0)?;
        if open
            .get(&args.id)
            .is_none_or(|entry| entry.session != args.session)
        {
            return Ok(false);
        }
        if let Some(entry) = open.remove(&args.id)
            && let Some(cancel) = entry.checking
        {
            cancel.store(true, Ordering::Release);
        }
        Ok(true)
    }

    pub(crate) fn shutdown(&self) -> Result<()> {
        let mut open = lock(&self.0)?;
        for entry in open.values() {
            if let Some(cancel) = &entry.checking {
                cancel.store(true, Ordering::Release);
            }
        }
        open.clear();
        Ok(())
    }
}

fn cwd(project: &LanguageProject) -> Result<Option<&Path>> {
    let root = Path::new(&project.bin_path);
    if root.as_os_str().is_empty() {
        return Ok(None);
    }
    if !root.is_absolute() || !Path::new(&project.bin_bin).starts_with(root) || !root.is_dir() {
        return Err(Error::new(
            "selection",
            "The selected Node directory is unavailable",
        ));
    }
    Ok(Some(root))
}

fn check_manifest(
    project: &LanguageProject,
    revision: &str,
    cancel: &AtomicBool,
    home: Option<&Path>,
) -> Result<Receipt> {
    let (package, source) = document(&project.path)?;
    if !package.exists || package.revision != revision {
        return Err(conflict());
    }
    let cwd = cwd(project)?;
    let mut names = Vec::new();
    let mut rows = Vec::new();
    for (is_dev, entries) in [
        (false, package.dependencies),
        (true, package.dev_dependencies),
    ] {
        for row in entries {
            if let Some(name) = ranges::target(&row.name, &row.value) {
                names.push(name);
                rows.push((row, is_dev));
            }
        }
    }
    // npm-check-updates also considers optionalDependencies and packageManager.
    // Neither is a writable row in the original dependency table.
    let json: serde_json::Value = serde_json::from_str(&source.text).map_err(|_| conflict())?;
    if let Some(optional) = json["optionalDependencies"].as_object() {
        names.extend(
            optional
                .iter()
                .filter_map(|(name, spec)| ranges::target(name, spec.as_str()?)),
        );
    }
    if let Some(manager) = json["packageManager"].as_str()
        && let Some((name, spec)) = manager.rsplit_once('@')
        && let Some(target) = ranges::target(name, spec)
    {
        names.push(target);
    }
    let wildcard = ranges::preferred(rows.iter().map(|(entry, _)| entry.value.as_str()));
    let metadata = registry::query(&project.path, cwd, &names, cancel, home)?;
    let changes = rows
        .into_iter()
        .zip(names)
        .filter_map(|((row, is_dev), name)| {
            let latest = ranges::suggestion(&row.value, metadata.get(&name)?, &wildcard)?;
            Some(Change {
                name: row.name,
                is_dev,
                latest,
            })
        })
        .collect();
    Ok(Receipt {
        revision: package.revision,
        cwd: cwd.map(Path::to_owned),
        changes,
    })
}

impl NodeModule {
    pub(crate) fn open_package(&self, id: String) -> Result<ProjectPackage> {
        use std::sync::atomic::AtomicU64;
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let session = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = self.projects.project_directory(&id)?;
        let mut package = super::read(&root)?;
        if package.exists {
            let mut open = lock(&self.updates.0)?;
            let drawer = open.entry(id).or_default();
            if drawer.session > session {
                return Err(conflict());
            }
            if let Some(cancel) = drawer.checking.take() {
                cancel.store(true, Ordering::Release);
            }
            *drawer = Drawer {
                session,
                ..Default::default()
            };
            package.session = session;
        }
        Ok(package)
    }

    fn check_packages(&self, args: Check) -> Result<Vec<Change>> {
        let project = self.projects.registered_project(&args.id)?;
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut open = lock(&self.updates.0)?;
            let entry = open
                .get_mut(&args.id)
                .filter(|d| d.session == args.session)
                .ok_or_else(conflict)?;
            if entry.checking.is_some() {
                return Err(busy());
            }
            entry.checking = Some(Arc::clone(&cancel));
        }
        let home = self.npm_home().ok();
        let result = check_manifest(&project, &args.revision, &cancel, home.as_deref()).and_then(
            |receipt| {
                let current = self.projects.registered_project(&args.id)?;
                if project.path != current.path
                    || cwd(&current)? != receipt.cwd.as_deref()
                    || super::read(&current.path)?.revision != receipt.revision
                {
                    return Err(conflict());
                }
                Ok(receipt)
            },
        );
        let mut open = lock(&self.updates.0)?;
        let entry = open
            .get_mut(&args.id)
            .filter(|e| {
                e.checking
                    .as_ref()
                    .is_some_and(|active| Arc::ptr_eq(active, &cancel))
            })
            .ok_or_else(|| Error::new("cancelled", "Package drawer closed"))?;
        entry.checking = None;
        let receipt = result?;
        let result = receipt.changes.clone();
        entry.last = Some(receipt);
        Ok(result)
    }

    fn save_package(&self, args: Save) -> Result<Saved> {
        if !args.confirmed || args.changes.is_empty() {
            return Err(Error::new(
                "confirmation",
                "Confirm selected package updates",
            ));
        }
        self.projects.with_registered_project(&args.id, |project| {
            let mut open = lock(&self.updates.0)?;
            let drawer = open
                .get_mut(&args.id)
                .filter(|d| d.session == args.session)
                .ok_or_else(conflict)?;
            if drawer.checking.is_some() {
                return Err(busy());
            }
            let receipt = drawer.last.as_mut().ok_or_else(conflict)?;
            if receipt.revision != args.revision || receipt.cwd.as_deref() != cwd(&project)? {
                return Err(conflict());
            }
            let (file, source) = document(&project.path)?;
            if file.revision != receipt.revision {
                return Err(conflict());
            }
            let selected: HashSet<_> = args.changes.iter().collect();
            let allowed: HashSet<_> = receipt.changes.iter().collect();
            if selected.len() != args.changes.len() || !selected.is_subset(&allowed) {
                return Err(Error::new("selection", "Select only the proposed updates"));
            }
            let text = rewrite(&source.text, &args.changes)?;
            let saved = files::save_private_config_bound(
                &file.path,
                &project.path,
                &text,
                &source.revision,
                &file.identity,
            )?;
            // A concurrent writer can win immediately after our atomic rename.
            // Never transfer an earlier set of suggestions to their new document.
            let mut package = match verified_save(&project.path, &saved.revision) {
                Ok(package) => package,
                Err(err) => {
                    drawer.last = None;
                    return Err(err);
                }
            };
            package.session = args.session;
            receipt.revision.clone_from(&package.revision);
            receipt.changes.retain(|change| !selected.contains(change));
            Ok(Saved {
                package,
                remaining: receipt.changes.clone(),
            })
        })
    }

    pub(crate) fn package_operations(&self) -> [ModuleOperation<'_>; 3] {
        [
            ModuleOperation::new("packageJsonUpdate", |args| self.check_packages(args)),
            ModuleOperation::new("savePackage", |args| self.save_package(args)),
            ModuleOperation::new("releasePackage", |args| self.updates.release(args)),
        ]
    }
}

// Keep JSON property order local to this manifest. Enabling serde_json's
// preserve_order feature would also change unrelated persisted documents.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Ordered {
    Object(IndexMap<String, Ordered>),
    Array(Vec<Ordered>),
    Scalar(serde_json::Value),
}

fn verified_save(root: &Path, revision: &str) -> Result<ProjectPackage> {
    if let Ok((package, source)) = document(root)
        && package.exists
        && source.revision == revision
    {
        return Ok(package);
    }
    Err(Error::new(
        "saved",
        "package.json was saved, but its contents changed or could not be reopened. Reload the project.",
    ))
}

fn rewrite(text: &str, changes: &[Change]) -> Result<String> {
    let mut file: IndexMap<String, Ordered> = serde_json::from_str(text).map_err(|_| conflict())?;
    for row in changes {
        let group = if row.is_dev {
            "devDependencies"
        } else {
            "dependencies"
        };
        let Some(Ordered::Object(map)) = file.get_mut(group) else {
            return Err(conflict());
        };
        let Some(Ordered::Scalar(serde_json::Value::String(current))) = map.get_mut(&row.name)
        else {
            return Err(conflict());
        };
        current.clone_from(&row.latest);
    }
    serde_json::to_string_pretty(&file).map_err(|e| Error::new("packageJson", e))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_saved_contents_can_receive_remaining_suggestions() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let path = root.join("package.json");
        std::fs::write(&path, "{}").unwrap();
        let (_, source) = document(&root).unwrap();
        assert!(verified_save(&root, &source.revision).is_ok());
        std::fs::write(&path, r#"{"dependencies":{"a":"1"}}"#).unwrap();
        assert!(matches!(verified_save(&root,&source.revision),Err(e) if e.code=="saved"));
        std::fs::remove_file(path).unwrap();
        assert!(matches!(verified_save(&root,&source.revision),Err(e) if e.code=="saved"));
    }
}
