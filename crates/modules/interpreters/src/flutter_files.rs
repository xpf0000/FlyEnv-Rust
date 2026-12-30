//! Local Flutter project configuration. The caller owns project serialization and SDK commands.
use flyenv_core::files::{checked_private_file, read_config, save_private_config};
use flyenv_module_api::files::ConfigFile;
use flyenv_shared::{Error, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::json;
use serde_yaml_ng::{Mapping, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::{Component, Path, PathBuf},
};
use tempfile::NamedTempFile;

mod native;
mod pubspec;
#[cfg(all(test, target_os = "macos"))]
mod tests;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Config {
    pub(super) revision: String,
    pub(super) project_name: String,
    pub(super) org_name: String,
    pub(super) package_names: PackageNames,
    pub(super) dependencies: Vec<Dependency>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct PackageNames {
    pub(super) android: String,
    pub(super) ios: String,
    pub(super) web: String,
    pub(super) desktop: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Dependency {
    pub(super) name: String,
    #[serde(default)]
    pub(super) version: String,
    #[serde(default)]
    pub(super) is_dev: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct PlatformFiles {
    pub(super) android: String,
    pub(super) ios: String,
    pub(super) web: String,
    pub(super) windows: String,
    pub(super) linux: String,
    pub(super) macos: String,
}

impl PlatformFiles {
    fn entries(&self) -> [(&'static str, &str); 6] {
        [
            ("android", self.android.trim()),
            ("ios", self.ios.trim()),
            ("macos", self.macos.trim()),
            ("web", self.web.trim()),
            ("windows", self.windows.trim()),
            ("linux", self.linux.trim()),
        ]
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Settings {
    #[serde(default)]
    pub(super) project_name: String,
    #[serde(default)]
    pub(super) org_name: String,
    #[serde(default)]
    pub(super) package_names: PackageNames,
    pub(super) dependencies: Vec<Dependency>,
    #[serde(default)]
    pub(super) firebase_files: PlatformFiles,
    #[serde(default)]
    pub(super) app_icons: PlatformFiles,
}

#[derive(Debug, Default)]
pub(super) struct Applied {
    pub(super) logs: Vec<String>,
    pub(super) warnings: Vec<String>,
    pub(super) has_icon_config: bool,
}

impl Applied {
    /// Only the submitted packages are a request to run pub. Dependencies
    /// preserved from a project template don't count as user selections.
    pub(super) fn requires_pub_get(&self, submitted: &[Dependency]) -> bool {
        self.has_icon_config || submitted.iter().any(|row| !row.name.trim().is_empty())
    }
}

const PUBSPEC: &str = "pubspec.yaml";
const FIREBASE: [(&str, &str); 6] = [
    ("android", "android/app/google-services.json"),
    ("ios", "ios/Runner/GoogleService-Info.plist"),
    ("macos", "macos/Runner/GoogleService-Info.plist"),
    ("web", "web/firebase-options.json"),
    ("windows", "windows/firebase_app_id_file.json"),
    ("linux", "linux/firebase_app_id_file.json"),
];

struct Snapshot {
    files: BTreeMap<PathBuf, ConfigFile>,
    firebase: BTreeMap<&'static str, Vec<u8>>,
    yaml: Value,
    revision: String,
}

// Check even dangling links and missing descendants before mkdir or creating a new file.
fn exists(path: &Path) -> Result<bool> {
    if !path.is_absolute() || path.components().any(|p| p == Component::ParentDir) {
        return Err(Error::new("outsideRoot", path.display()));
    }
    let mut current = PathBuf::new();
    for component in path.components() {
        current.push(component);
        match current.symlink_metadata() {
            Ok(meta) if meta.is_symlink() => {
                return Err(Error::new("ownership", current.display()));
            }
            Ok(_) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            Err(err) => return Err(err.into()),
        }
    }
    Ok(true)
}

fn source(dir: &Path, raw: &str) -> Result<PathBuf> {
    let path = dir.join(raw);
    if !exists(&path)? || !path.is_file() {
        return Err(Error::new("missing", path.display()));
    }
    Ok(path)
}

fn firebase_bytes(path: &Path) -> Result<Vec<u8>> {
    const MAX: u64 = 4 * 1024 * 1024;
    let mut data = Vec::new();
    fs::File::open(path)?.take(MAX + 1).read_to_end(&mut data)?;
    if data.len() as u64 > MAX {
        return Err(Error::new("tooLarge", path.display()));
    }
    Ok(data)
}

impl Snapshot {
    fn load(dir: &Path) -> Result<Self> {
        if !exists(dir)? || !dir.is_dir() || dir.canonicalize()? != dir {
            return Err(Error::new("path", "Invalid Flutter project directory"));
        }
        let mut files = BTreeMap::new();
        let mut hash = Sha256::new();
        hash.update(dir.as_os_str().as_encoded_bytes());
        for rel in native::paths(dir)? {
            let path = dir.join(&rel);
            if exists(&path)? {
                checked_private_file(&path, dir)?;
                let file = read_config(&path, dir)?;
                hash.update([0]);
                hash.update(rel.as_os_str().as_encoded_bytes());
                hash.update(file.revision.as_bytes());
                files.insert(rel, file);
            }
        }
        let mut firebase = BTreeMap::new();
        for (_, rel) in FIREBASE {
            let path = dir.join(rel);
            if exists(&path)? {
                checked_private_file(&path, dir)?;
                let data = firebase_bytes(&path)?;
                hash.update([0]);
                hash.update(rel);
                hash.update(Sha256::digest(&data));
                firebase.insert(rel, data);
            }
        }
        let text = &files
            .get(Path::new(PUBSPEC))
            .ok_or_else(|| Error::new("missing", PUBSPEC))?
            .text;
        let yaml: Value =
            serde_yaml_ng::from_str(text).map_err(|err| Error::new("pubspec", err))?;
        if !yaml.is_mapping() {
            return Err(Error::new("pubspec", "Expected a YAML mapping"));
        }
        Ok(Self {
            files,
            firebase,
            yaml,
            revision: format!("{:x}", hash.finalize()),
        })
    }

    fn text(&self, rel: &str) -> Option<&str> {
        self.files.get(Path::new(rel)).map(|f| f.text.as_str())
    }

    fn config(&self) -> Result<Config> {
        let package_names = native::packages(self)?;
        let id = if package_names.android.is_empty() {
            &package_names.ios
        } else {
            &package_names.android
        };
        let org_name = id
            .rsplit_once('.')
            .map_or("com.example", |(org, _)| org)
            .to_owned();
        Ok(Config {
            revision: self.revision.clone(),
            project_name: self.yaml["name"].as_str().unwrap_or_default().to_owned(),
            org_name,
            package_names,
            dependencies: pubspec::dependencies(&self.yaml)?,
        })
    }

    fn copy_firebase(&self, dir: &Path, rel: &str, raw: &str) -> Result<()> {
        let data = firebase_bytes(&source(dir, raw)?)?;
        let path = dir.join(rel);
        let parent = path.parent().ok_or_else(|| Error::new("path", rel))?;
        if !exists(parent)? {
            fs::create_dir_all(parent)?;
        }
        if !exists(parent)? || parent.canonicalize()? != parent {
            return Err(Error::new("ownership", rel));
        }
        let mut staged = NamedTempFile::new_in(parent)?;
        staged.write_all(&data)?;
        staged.as_file().sync_all()?;
        if let Some(old) = self.firebase.get(rel) {
            checked_private_file(&path, dir)?;
            if &firebase_bytes(&path)? != old {
                return Err(Error::new("conflict", rel));
            }
            staged.persist(path).map_err(|err| err.error)?;
        } else {
            staged.persist_noclobber(path).map_err(|err| err.error)?;
        }
        Ok(())
    }
}

pub(super) fn read(dir: &Path) -> Result<Config> {
    Snapshot::load(dir)?.config()
}

pub(super) fn apply(dir: &Path, revision: &str, settings: &Settings) -> Result<Applied> {
    let snapshot = Snapshot::load(dir)?;
    if snapshot.revision != revision {
        return Err(Error::new(
            "conflict",
            "Flutter project configuration changed",
        ));
    }
    let mut result = Applied::default();
    let name = pubspec::save(dir, &snapshot, settings, &mut result)?;
    native::sync(dir, &snapshot, settings, &name, &mut result);
    for (platform, raw) in settings.firebase_files.entries() {
        if raw.is_empty() {
            continue;
        }
        if let Some((_, rel)) = FIREBASE.iter().find(|(key, _)| *key == platform) {
            match snapshot.copy_firebase(dir, rel, raw) {
                Ok(()) => result
                    .logs
                    .push(format!("Firebase file applied for {platform}")),
                Err(e) => result.warnings.push(format!("Firebase {platform}: {e}")),
            }
        }
    }
    Ok(result)
}
