//! Resolve the old path tuple against a fresh native installation list.
use super::source::{RequestedModule, SavedDirectory, SavedInstallation};
use crate::{installed::QueryMode, registry::ModuleRegistry};
use flyenv_module_api::service::Installation;
use flyenv_platform::version_cache::Fingerprint;
use flyenv_shared::{Error, Result, directory_batch::DirectoryBatch};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Outcome {
    module: String,
    changed: bool,
    directories: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    selected: Option<PathBuf>,
    notes: usize,
    warnings: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<Error>,
}

impl Outcome {
    fn new(module: String) -> Self {
        Self {
            module,
            changed: false,
            directories: 0,
            selected: None,
            notes: 0,
            warnings: Vec::new(),
            error: None,
        }
    }

    pub(super) fn failed(module: String, error: Error) -> Self {
        let mut outcome = Self::new(module);
        outcome.error = Some(error);
        outcome
    }
}

fn original_wrapper(module: &str, old: &Path, new: &Path) -> bool {
    let names = (
        old.file_name().and_then(|name| name.to_str()),
        new.file_name().and_then(|name| name.to_str()),
    );
    old.parent() == new.parent()
        && matches!(
            (module, names),
            ("mysql", (Some("mysqld_safe"), Some("mysqld")))
                | (
                    "mariadb",
                    (Some("mariadbd-safe" | "mysqld_safe"), Some("mariadbd"))
                )
        )
}

fn apache_wrapper_target(wrapper: &Path) -> Option<PathBuf> {
    const LIMIT: usize = 16 * 1024;
    let mut script = String::new();
    File::open(wrapper)
        .ok()?
        .take((LIMIT + 1) as u64)
        .read_to_string(&mut script)
        .ok()?;
    if script.len() > LIMIT {
        return None;
    }
    let mut targets = script.lines().filter_map(|line| {
        let line = line.trim();
        line.strip_prefix("HTTPD=")
            .or_else(|| line.strip_prefix("export HTTPD="))
    });
    let literal = targets.next()?;
    if targets.next().is_some() {
        return None;
    }
    let quoted = literal
        .strip_prefix('\'')
        .and_then(|rest| rest.strip_suffix('\''))
        .or_else(|| literal.strip_prefix('"')?.strip_suffix('"'));
    let path = quoted.unwrap_or(literal);
    if quoted.is_none() && path.chars().any(char::is_whitespace) {
        return None;
    }
    let path_is_literal = path
        .chars()
        .all(|c| !matches!(c, '$' | '`' | '\\' | '\'' | '"' | ';' | '|') && !c.is_control());
    let path = Path::new(path);
    if !path_is_literal || !path.is_absolute() {
        return None;
    }
    path.canonicalize().ok()
}

fn apache_wrapper_matches(old: &Path, row: &Installation) -> bool {
    let shipped = match row.source.as_str() {
        "System" => {
            old == Path::new("/usr/sbin/apachectl") && row.bin == Path::new("/usr/sbin/httpd")
        }
        "Homebrew" | "MacPorts" => old == row.bin.with_file_name("apachectl"),
        _ => false,
    };
    shipped && apache_wrapper_target(old).as_ref() == Some(&row.bin)
}

fn same_version(module: &str, original: &str, current: &str) -> bool {
    original == current
        || module == "java" && flyenv_platform::java::same_original_version(original, current)
}

fn match_installation<'a>(
    module: &str,
    old: &SavedInstallation,
    rows: &'a [Installation],
    observed: &BTreeMap<PathBuf, Fingerprint>,
) -> Option<&'a Installation> {
    let (root, bin) = old.still_available()?;
    let mut found = rows.iter().filter(|row| {
        same_version(module, &old.version, &row.version)
            && row.install_dir == root
            && (row.bin == bin
                || original_wrapper(module, bin, &row.bin)
                || module == "apache" && apache_wrapper_matches(bin, row))
    });
    let row = found.next()?;
    if found.next().is_some() || row.bin.canonicalize().ok().as_ref() != Some(&row.bin) {
        return None;
    }
    observed
        .get(&row.bin)
        .filter(|stamp| Fingerprint::read(&row.bin).is_ok_and(|current| &current == *stamp))
        .map(|_| row)
}

pub(super) fn apply(
    registry: &ModuleRegistry,
    batch: &DirectoryBatch,
    id: &str,
    requested: RequestedModule,
) -> Result<Outcome> {
    flyenv_platform::command::check_active()?;
    let mut result = Outcome::new(id.into());
    if requested.invalid_entries > 0 {
        result.warnings.push(format!(
            "{} original entries could not be used",
            requested.invalid_entries
        ));
    }
    let selected = requested
        .selection
        .as_ref()
        .filter(|selection| selection.still_available().is_some());
    if requested.selection.is_some() && selected.is_none() {
        result
            .warnings
            .push("The original installation is missing or changed after preview".into());
    }
    let notes: Vec<_> = requested
        .notes
        .iter()
        .filter(|(old, _)| old.still_available().is_some())
        .collect();
    if notes.len() != requested.notes.len() {
        result
            .warnings
            .push("Some version notes refer to installations that are missing or changed".into());
    }
    let module = registry.get(id)?;
    let unsupported = || {
        Error::new(
            "unsupported_capability",
            "This module cannot restore version preferences",
        )
    };
    let preferences = module.preferences().ok_or_else(unsupported)?;
    let provider = module.installations().ok_or_else(unsupported)?;
    let restored = registry.with_version_preferences(id, || {
        flyenv_platform::command::check_active()?;
        let mut profile = preferences.get_preferences()?;
        let previous_count = profile.dirs.len();
        let mut seen: BTreeSet<_> = profile
            .dirs
            .iter()
            .map(|path| path.canonicalize().unwrap_or_else(|_| path.clone()))
            .collect();
        let mut missing_directory = false;
        for directory in &requested.directories {
            if let Some(path) = directory.still_available() {
                if seen.insert(path.to_owned()) {
                    profile.dirs.push(path.to_owned());
                }
            } else {
                missing_directory = true;
            }
        }
        if missing_directory {
            result
                .warnings
                .push("Some scan directories are missing or changed after preview".into());
        }
        let checked_dirs = |dirs: &[PathBuf]| {
            dirs.iter()
                .map(|dir| SavedDirectory::inspect(dir))
                .collect::<Vec<_>>()
        };
        let directory_identity = checked_dirs(&profile.dirs);
        // The normal scan also updates the provider's service-selection map.
        // Publish approved canonical directories before giving them to the provider.
        if profile.dirs.len() != previous_count {
            profile = preferences.save_preferences(profile)?;
            result.changed = true;
            result.directories = profile.dirs.len().saturating_sub(previous_count);
            registry.preferences_saved(id, &profile.dirs)?;
        }
        if selected.is_none() && notes.is_empty() {
            return Ok(());
        }
        let changed_scan = || {
            Error::new(
                "importConflict",
                "Scan inputs changed; version choices and notes were skipped",
            )
        };
        if directory_identity != checked_dirs(&profile.dirs) {
            return Err(changed_scan());
        }
        let revision = provider.installation_revision();
        let environment = registry.observe_environment();
        let list = registry.installed(id, &profile.dirs, QueryMode::Refresh, batch, environment)?;
        if let Some(error) = &list.error {
            return Err(error.clone());
        }
        let observed = registry.scan_identities(&list)?.ok_or_else(changed_scan)?;

        let mut after = profile.clone();
        let mut saved_selection = None;
        if let Some(old) = selected {
            if let Some(row) = match_installation(id, old, &list.items, &observed) {
                if after.selected.is_empty() {
                    after.selected = row.bin.to_string_lossy().into_owned();
                    saved_selection = Some(row.bin.clone());
                } else if after.selected != row.bin.to_string_lossy() {
                    result
                        .warnings
                        .push("The current version selection was kept".into());
                }
            } else {
                result
                    .warnings
                    .push("The original selection did not match a verified installation".into());
            }
        }
        let mut by_installation: BTreeMap<(&str, String), BTreeSet<&str>> = BTreeMap::new();
        let mut missing_notes = 0;
        for (old, note) in &notes {
            if let Some(row) = match_installation(id, old, &list.items, &observed)
                && let Some(bin) = row.bin.to_str()
            {
                // Keep the native, verified identity. Exported paths may use
                // a symlink or an older directory convention.
                let key = if preferences.versioned_notes() {
                    serde_json::json!([
                        id,
                        row.version,
                        bin.replace('\\', "/"),
                        row.install_dir.to_string_lossy().replace('\\', "/")
                    ])
                    .to_string()
                } else {
                    bin.to_owned()
                };
                by_installation.entry((bin, key)).or_default().insert(note);
            } else {
                missing_notes += 1;
            }
        }
        if missing_notes > 0 {
            result
                .warnings
                .push("Version notes without verified installations were skipped".into());
        }
        let mut saved_notes = 0;
        for ((bin, key), texts) in by_installation {
            if texts.len() > 1 {
                result
                    .warnings
                    .push("Different notes for the same installation were skipped".into());
            } else if !after.notes.contains_key(bin)
                && let Some(note) = texts.first()
                && let std::collections::btree_map::Entry::Vacant(entry) = after.notes.entry(key)
            {
                entry.insert((*note).into());
                saved_notes += 1;
            }
        }
        if after != profile {
            flyenv_platform::command::check_active()?;
            if directory_identity != checked_dirs(&profile.dirs)
                || revision != provider.installation_revision()
                || environment != registry.observe_environment()
                || registry.scan_identities(&list)?.is_none()
            {
                return Err(changed_scan());
            }
            preferences.save_preferences(after)?;
            result.changed = true;
            result.selected = saved_selection;
            result.notes = saved_notes;
        }
        Ok(())
    });
    if let Err(error) = restored {
        result.error = Some(error);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apache_wrapper_target_uses_the_literal_not_the_sibling_name() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let base = directory.path().canonicalize()?;
        let wrapper = base.join("apachectl");
        let sibling = base.join("httpd");
        let keg = base.join("Active keg");
        let target = keg.join("httpd");
        std::fs::create_dir(keg)?;
        std::fs::write(&target, "server")?;
        std::fs::write(&sibling, "other server")?;
        let opt = base.join("opt");
        std::os::unix::fs::symlink(target.parent().unwrap(), &opt)?;
        std::fs::write(
            &wrapper,
            format!("HTTPD='{}'\n", opt.join("httpd").display()),
        )?;
        assert_eq!(apache_wrapper_target(&wrapper), Some(target));
        std::fs::write(&wrapper, "HTTPD='/opt/$FORMULA/bin/httpd'\n")?;
        assert_eq!(apache_wrapper_target(&wrapper), None);
        std::fs::write(
            &wrapper,
            "HTTPD='/opt/a/httpd'\nexport HTTPD='/opt/b/httpd'\n",
        )?;
        assert_eq!(apache_wrapper_target(&wrapper), None);
        Ok(())
    }

    #[test]
    fn original_version_exceptions_are_limited_to_source_proven_cases() {
        assert!(same_version("java", "1.8.0", "1.8.0_402"));
        assert!(!same_version("java", "1.8.0", "1.8.0_402-bogus"));
        assert!(!same_version("nginx", "1.8.0", "1.8.0_402"));
        assert!(!original_wrapper(
            "apache",
            Path::new("/opt/bin/apachectl"),
            Path::new("/opt/bin/httpd")
        ));
        assert!(original_wrapper(
            "mysql",
            Path::new("/opt/bin/mysqld_safe"),
            Path::new("/opt/bin/mysqld")
        ));
        assert!(original_wrapper(
            "mariadb",
            Path::new("/opt/bin/mariadbd-safe"),
            Path::new("/opt/bin/mariadbd")
        ));
        assert!(!original_wrapper(
            "mariadb",
            Path::new("/opt/bin/mariadbd-safe"),
            Path::new("/opt/bin/mysqld")
        ));
    }
}
