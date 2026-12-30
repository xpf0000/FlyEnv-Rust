//! Managed PATH switching. Only the row selected from the registry supplies
//! a target. No filesystem path or executable comes from a privilege prompt.
use super::{conflict, directory, utf8};
use crate::command_env::priority::{self, Link, identity, plain};
use flyenv_module_api::service::Installation;
use flyenv_platform::{windows_environment as env, windows_helper::HomeVariable, windows_link};
use flyenv_shared::{Error, Result};
use std::collections::BTreeMap;
use std::{fs, io::Write, path::Path};

pub(super) fn resolve(path: &str) -> Option<String> {
    fs::canonicalize(path).ok()?.to_str().map(plain)
}

fn links(base: &Path) -> Result<Vec<Link>> {
    let Some(env) = directory(base, "env", false)? else {
        return Ok(vec![]);
    };
    let mut result = vec![];
    for entry in fs::read_dir(env)? {
        let file = entry?;
        let path = file.path();
        // read_link supports NTFS junctions and symbolic links, not ordinary
        // directories or unrelated reparse tags.
        if fs::read_link(&path).is_err() {
            continue;
        }
        let root = utf8(&path)?;
        let resolved = resolve(&root).filter(|dir| Path::new(dir).is_dir());
        result.push(Link {
            name: file.file_name().to_string_lossy().into_owned(),
            root,
            resolved,
        });
    }
    priority::order(&mut result);
    Ok(result)
}

// localForage's flyenv-app-env-dir also records the selected real
// directory for non-NTFS installations. A read failure is not a license
// to replace the other bindings with an empty map.
const SAVED: &str = "flyenv-app-env-dir.json";
pub(super) fn saved(base: &Path) -> Option<BTreeMap<String, String>> {
    let parent = directory(base, super::METADATA, false).ok()??;
    if parent.join(SAVED).is_symlink() {
        return None;
    }
    flyenv_shared::preferences::read(&parent, SAVED).ok()
}

pub(super) fn targets(base: &Path) -> Result<Vec<String>> {
    let mut targets: Vec<_> = links(base)?
        .into_iter()
        .filter_map(|l| l.resolved.map(|target| identity(&target)))
        .collect();
    targets.extend(
        saved(base)
            .unwrap_or_default()
            .values()
            .map(|dir| identity(dir)),
    );
    targets.sort();
    targets.dedup();
    Ok(targets)
}

fn find<'a>(links: &'a [Link], flag: &str) -> Option<&'a Link> {
    links
        .iter()
        .find(|link| link.name.eq_ignore_ascii_case(flag))
}

fn composer(item: &Installation) -> Result<Option<String>> {
    let bin = item.bin.parent().ok_or_else(conflict)?;
    for (name, bytes) in [
        ("composer.bat", "@echo off\nphp \"%~dp0composer.phar\" %*"),
        (
            "composer",
            "#!/usr/bin/env bash\nexec php \"$(dirname \"${BASH_SOURCE[0]}\")/composer.phar\" \"$@\"",
        ),
    ] {
        let path = bin.join(name);
        if !path.try_exists()? {
            let mut file = fs::File::create_new(path)?;
            file.write_all(bytes.as_bytes())?;
            file.sync_all()?;
        }
    }
    let vars = env::snapshot();
    for (key, entry) in [
        ("composer_home", r"%COMPOSER_HOME%\vendor\bin"),
        ("appdata", r"%APPDATA%\Composer\vendor\bin"),
    ] {
        if vars
            .get(key)
            .is_some_and(|value| Path::new(value).is_absolute())
        {
            return Ok(Some(entry.into()));
        }
    }
    Ok(None)
}

pub(super) struct PathPlan {
    previous: Vec<Link>,
    flag: &'static str,
    target: String,
    expected_junction: bool,
    pub(super) enabled: bool,
    vendor: Option<String>,
    home: String,
    pub snapshot: String,
    pub entries: Vec<String>,
}

impl PathPlan {
    pub fn remember(&self, base: &Path, parent: &Path, prior: &mut Vec<String>) -> bool {
        let mut persisted = false;
        let mut selected = saved(base);
        if let Some(values) = selected.as_mut() {
            if let Some(old) = values.remove(self.flag) {
                prior.retain(|path| *path != identity(&old));
            }
            if self.enabled {
                values.insert(self.flag.to_string(), self.target.clone());
            }
            persisted = flyenv_shared::preferences::write(parent, SAVED, values).is_ok();
        }
        prior.retain(|path| *path != identity(&self.target));
        if self.enabled {
            prior.push(identity(&self.target));
        }
        prior.sort();
        prior.dedup();
        persisted
    }

    pub fn home(&self) -> Option<HomeVariable<'_>> {
        match (self.enabled, self.flag) {
            (true, "java") => Some(HomeVariable::Java(&self.home)),
            (true, "gradle") => Some(HomeVariable::Gradle(&self.home)),
            (true, "erlang") => Some(HomeVariable::Erlang(&self.home)),
            _ => None,
        }
    }

    pub fn prepare(
        base: &Path,
        flag: &'static str,
        item: &Installation,
        enabled: bool,
    ) -> Result<Self> {
        if flag.is_empty()
            || !flag
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err(conflict());
        }
        let target = utf8(&item.install_dir)?;
        let env_dir = directory(base, "env", enabled)?;
        let mut previous = links(base)?;
        if let Some(old) = find(&previous, flag) {
            let path = Path::new(&old.root);
            fs::read_link(path)?;
            // A plain directory is never removed. Do not recursively follow
            // or delete anything at the other end of a junction.
            fs::remove_dir(path)?;
        }
        let mut home = target.clone();
        let mut expected_junction = false;
        let mut vendor = None;
        if enabled {
            let folder = env_dir.ok_or_else(conflict)?;
            let link = folder.join(flag);
            expected_junction = windows_link::supported(&utf8(&folder)?, &target);
            let after = links(base)?;
            let current = find(&after, flag);
            if current.is_some_and(|l| !l.matches(&target)) {
                return Err(conflict());
            }
            if expected_junction && current.is_none() {
                let created = windows_link::create(&link, &target);
                if !find(&links(base)?, flag).is_some_and(|l| l.matches(&target)) {
                    created?;
                    return Err(Error::new(
                        "environment",
                        format!("Failed to create FlyEnv junction {}", link.display()),
                    ));
                }
            }
            if let Some(actual) = find(&links(base)?, flag) {
                if !actual.matches(&target) {
                    return Err(conflict());
                }
                home = actual.root.clone();
            }
            if flag == "composer" {
                vendor = composer(item)?;
            }
            if flag == "erlang" {
                // The original best-effort companion write is never elevated.
                use winreg::{
                    RegKey,
                    enums::{HKEY_LOCAL_MACHINE, KEY_SET_VALUE},
                };
                if let Err(error) = RegKey::predef(HKEY_LOCAL_MACHINE)
                    .open_subkey_with_flags(
                        r"SYSTEM\CurrentControlSet\Control\FileSystem",
                        KEY_SET_VALUE,
                    )
                    .and_then(|key| key.set_value("LongPathsEnabled", &1u32))
                {
                    tracing::debug!(kind = ?error.kind(), "Could not enable long paths for Erlang");
                }
            }
        } else {
            previous.retain(|link| link.name.eq_ignore_ascii_case(flag));
        }
        let mut plan = Self {
            previous,
            flag,
            target,
            enabled,
            expected_junction,
            vendor,
            home,
            snapshot: super::current_raw()?,
            entries: vec![],
        };
        plan.entries = plan.rebuild(base, &plan.snapshot)?;
        Ok(plan)
    }

    pub fn rebuild(&self, base: &Path, raw: &str) -> Result<Vec<String>> {
        let mut current = links(base)?;
        let selected = find(&current, self.flag);
        if self.enabled {
            if self.expected_junction && selected.is_none()
                || selected.is_some_and(|link| !link.matches(&self.target))
            {
                return Err(conflict());
            }
        } else if selected.is_some() {
            return Err(conflict());
        }
        let mut managed = vec![self.target.as_str()];
        for link in self
            .previous
            .iter()
            .chain(current.iter().filter(|_| self.enabled))
        {
            managed.push(&link.root);
            if let Some(resolved) = &link.resolved {
                managed.push(resolved)
            }
        }
        let legacy = raw
            .split(';')
            .filter(|entry| {
                !managed
                    .iter()
                    .any(|root| priority::managed(entry, root, resolve))
            })
            .map(String::from)
            .collect();
        if !self.enabled {
            return Ok(legacy);
        }
        if selected.is_none() {
            current.push(Link {
                name: self.flag.into(),
                root: self.target.clone(),
                resolved: Some(self.target.clone()),
            });
            priority::order(&mut current);
        }
        let mut entries = priority::priorities(&current, |item| Path::new(item).exists());
        entries.extend(self.vendor.clone());
        Ok(priority::prefer(legacy, entries))
    }
}
