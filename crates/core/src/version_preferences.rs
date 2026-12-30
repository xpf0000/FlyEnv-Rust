//! Private version-list preferences shared by modules which require a verified selection.
use crate::files::checked_private_file;
use crate::user_config;
use flyenv_module_api::preferences::VersionPreferences;
pub use flyenv_platform::discovery::installation_directory;
use flyenv_shared::lock;
use flyenv_shared::{Error, Result, preferences};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Mutex,
};

const FILE: &str = "preferences.json";

pub fn read(root: &Path) -> Result<VersionPreferences> {
    if root.canonicalize()? != root {
        return Err(Error::new("ownership", root.display()));
    }
    let path = root.join(FILE);
    if path.is_symlink() || path.try_exists()? {
        checked_private_file(&path, root)?;
    }
    preferences::read(root, FILE).map_err(|error| Error::new("preferences", error))
}

/// Call under the owning module's write lock. A missing installation can retain its
/// note and existing preference, but only a current verified row can become a new selection.
pub fn save(
    root: &Path,
    value: VersionPreferences,
    verified: impl FnOnce(&Path) -> Result<bool>,
) -> Result<VersionPreferences> {
    if value.dirs.iter().any(|dir| !dir.is_absolute()) {
        return Err(Error::new("preferences", "Scan directory must be absolute"));
    }
    let saved = read(root)?;
    if !value.selected.is_empty()
        && value.selected != saved.selected
        && !verified(Path::new(&value.selected))?
    {
        return Err(Error::new("selection", "Select a scanned executable"));
    }
    preferences::write(root, FILE, value).map_err(|error| Error::new("preferences", error))
}

// Original settings contain plain drive and UNC paths. Windows canonical
// scan rows keep their verbatim paths for every operation on the executable.
#[cfg(any(test, windows))]
fn windows_path(text: &str) -> String {
    flyenv_platform::discovery::windows::external_path(&text.replace('/', r"\"))
}
fn same_path(a: &Path, b: &Path) -> bool {
    #[cfg(windows)]
    if let (Some(a), Some(b)) = (a.to_str(), b.to_str()) {
        return windows_path(a).eq_ignore_ascii_case(&windows_path(b));
    }
    a == b
}
fn portable_path(path: PathBuf) -> PathBuf {
    #[cfg(windows)]
    if let Some(text) = path.to_str() {
        return PathBuf::from(windows_path(text));
    }
    path
}

#[test]
fn desktop_drive_and_unc_paths() {
    assert_eq!(
        windows_path(r"\\?\D:\Test\My SDK"),
        windows_path("D:/Test/My SDK")
    );
    assert_eq!(
        windows_path(r"\\?\UNC\server\share\SDK"),
        windows_path("//server/share/SDK")
    );
    assert_ne!(
        windows_path(r"\\?\D:\Test\bin"),
        windows_path("E:/Test/bin")
    );
}

type Resolver<'a> = dyn Fn(&Path, &str, Option<&Path>) -> Result<Option<PathBuf>> + 'a;

/// Opted-in providers keep the scan directories and the active
/// installation in the desktop's user.json. A saved path is a preference
/// only. A new selection must still pass the provider's current scan check.
pub struct Runtime<'a> {
    root: &'a Path,
    catalog: Option<Box<Resolver<'a>>>,
    accepts_bin: fn(&Path) -> bool,
    to_native: fn(&Path) -> std::path::PathBuf,
    to_original: fn(&Path) -> std::path::PathBuf,
}

pub fn runtime(root: &Path) -> Runtime<'_> {
    Runtime {
        root,
        catalog: None,
        accepts_bin: |_| true,
        to_native: Path::to_owned,
        to_original: Path::to_owned,
    }
}

impl<'a> Runtime<'a> {
    /// Exclude an obsolete launcher before any directory/version fallback.
    /// Keep the native selection, scan directories and original file intact.
    pub fn with_bin_filter(mut self, accepts: fn(&Path) -> bool) -> Self {
        self.accepts_bin = accepts;
        self
    }

    pub fn with_paths(
        mut self,
        to_native: fn(&Path) -> std::path::PathBuf,
        to_original: fn(&Path) -> std::path::PathBuf,
    ) -> Self {
        self.to_native = to_native;
        self.to_original = to_original;
        self
    }

    /// Module.resetCurrentVersion uses the saved version and installation
    /// directory. Some old records have no bin, or use a wrapper as their bin.
    /// Only an already scanned entry can supply such a missing binding.
    pub fn with_entries<T: 'a>(
        mut self,
        catalog: &'a Mutex<BTreeMap<PathBuf, T>>,
        locate: impl for<'b> Fn(&'b Path, &'b T) -> (&'b str, &'b Path) + 'a,
        same: fn(&str, &str) -> bool,
    ) -> Self {
        self.catalog = Some(Box::new(move |dir, version, hint| {
            let rows = lock(catalog)?;
            let mut matches = rows.iter().filter(|(path, entry)| {
                let (actual, root) = locate(path, entry);
                same_path(root, dir) && same(version, actual)
            });
            if let Some(bin) = hint {
                if matches.clone().any(|(path, _)| path == bin) {
                    return Ok(Some(bin.to_owned()));
                }
                let mut hinted = matches.clone().filter(|(path, _)| same_path(path, bin));
                if let Some((path, _)) = hinted.next()
                    && hinted.next().is_none()
                {
                    return Ok(Some(path.clone()));
                }
            }
            let candidate = matches.next();
            if matches.next().is_none()
                && let Some((bin, _)) = candidate
            {
                return Ok(Some(bin.clone()));
            }
            // Never carry an old identity over to a changed version at
            // the same executable. Keep an offline selection recoverable.
            Ok(hint
                .filter(|p| !rows.keys().any(|bin| same_path(bin, p)))
                .map(Path::to_owned))
        }));
        self
    }

    pub fn with_versions<T: 'a>(
        self,
        catalog: &'a Mutex<BTreeMap<PathBuf, T>>,
        version: fn(&T) -> &str,
    ) -> Self {
        // Use the discovery rule on both read and write for simple binaries.
        self.with_entries(
            catalog,
            move |bin, row| (version(row), installation_directory(bin)),
            |a, b| a == b,
        )
    }

    fn desktop(&self) -> Option<(&Path, &str)> {
        let profile = self.root.parent()?;
        let flag = self.root.file_name()?.to_str()?;
        user_config::supports(profile).then_some((profile, flag))
    }

    fn load(&self, profile: &Path, flag: &str) -> Result<(VersionPreferences, Option<String>)> {
        let mut value = read(self.root)?;
        let Some((revision, data)) = user_config::snapshot(profile)? else {
            return Ok((value, None));
        };
        if let Some(dirs) = data["setup"][flag].get("dirs") {
            value.dirs = dirs
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(serde_json::Value::as_str)
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .collect();
        }
        if let Some(current) = data["server"][flag].get("current")
            && current["bin"]
                .as_str()
                .map(Path::new)
                .is_none_or(self.accepts_bin)
        {
            let bin = current["bin"]
                .as_str()
                .map(Path::new)
                .filter(|p| p.is_absolute())
                .map(self.to_native);
            let selected = match (
                &self.catalog,
                current["path"]
                    .as_str()
                    .map(Path::new)
                    .filter(|p| p.is_absolute()),
                current["version"].as_str().filter(|v| !v.is_empty()),
            ) {
                (Some(catalog), Some(dir), Some(version)) => catalog(dir, version, bin.as_deref())?,
                _ => bin,
            };
            value.selected = selected
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();
        }
        Ok((value, Some(revision)))
    }

    pub fn read(&self) -> Result<VersionPreferences> {
        if let Some((profile, flag)) = self.desktop() {
            return self.load(profile, flag).map(|(value, _)| value);
        }
        read(self.root)
    }
    pub fn save(
        &self,
        value: VersionPreferences,
        verified: impl FnOnce(&Path) -> Result<(String, std::path::PathBuf)>,
    ) -> Result<VersionPreferences> {
        if let Some((profile, flag)) = self.desktop() {
            use serde_json::json;
            if value.dirs.iter().any(|dir| !dir.is_absolute()) {
                return Err(Error::new("preferences", "Scan directory must be absolute"));
            }
            let (before, expected) = self.load(profile, flag)?;
            let current = if before.selected == value.selected {
                None
            } else if value.selected.is_empty() {
                Some(json!({}))
            } else {
                let bin = Path::new(&value.selected);
                let (version, dir) = verified(bin)?;
                Some(
                    json!({"bin":portable_path((self.to_original)(bin)),"path":portable_path(dir),"version":version,
                    "enable":true,"typeFlag":flag}),
                )
            };
            if before.dirs != value.dirs || current.is_some() {
                user_config::with_revision(profile, |data, revision| {
                    if revision != expected.as_deref() {
                        return Err(Error::new(
                            "conflict",
                            "FlyEnv settings changed. Reload before saving.",
                        ));
                    }
                    if before.dirs != value.dirs {
                        let dirs = value
                            .dirs
                            .iter()
                            .cloned()
                            .map(portable_path)
                            .collect::<Vec<_>>();
                        user_config::set(data, &["setup", flag, "dirs"], json!(dirs))?;
                    }
                    if let Some(current) = current {
                        user_config::set(data, &["server", flag, "current"], current)?;
                    }
                    Ok(())
                })?;
            }
            if before.notes != value.notes {
                let mut local = read(self.root)?;
                local.notes = value.notes.clone();
                preferences::write(self.root, FILE, local)
                    .map_err(|error| Error::new("preferences", error))?;
            }
            return Ok(value);
        }
        save(self.root, value, |bin| verified(bin).map(|_| true))
    }
}
