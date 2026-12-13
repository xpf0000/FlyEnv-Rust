//! Read the package manifest belonging to an existing Node project.
#[cfg(target_os = "macos")]
mod ranges;
#[cfg(target_os = "macos")]
mod registry;
#[cfg(target_os = "macos")]
pub(crate) mod updates;
use flyenv_core::files;
use flyenv_module_api::files::ConfigFile;
use flyenv_shared::{Error, Result};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

#[derive(Serialize)]
pub(super) struct PackageEntry {
    pub(super) name: String,
    pub(super) value: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ProjectPackage {
    path: PathBuf,
    exists: bool,
    session: u64,
    revision: String,
    #[serde(skip)]
    identity: String,
    pub(super) scripts: Vec<PackageEntry>,
    dependencies: Vec<PackageEntry>,
    dev_dependencies: Vec<PackageEntry>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Manifest {
    scripts: Option<IndexMap<String, String>>,
    dependencies: Option<IndexMap<String, String>>,
    dev_dependencies: Option<IndexMap<String, String>>,
}

fn entries(group: Option<IndexMap<String, String>>) -> Vec<PackageEntry> {
    group
        .into_iter()
        .flatten()
        .map(|(name, value)| PackageEntry { name, value })
        .collect()
}

fn document(root: &Path) -> Result<(ProjectPackage, ConfigFile)> {
    if root.canonicalize()? != root {
        return Err(Error::new(
            "ownership",
            "Registered project directory changed",
        ));
    }
    let path = root.join("package.json");
    let exists = path.is_symlink() || path.try_exists()?;
    let (manifest, source, revision, identity) = if !exists {
        (
            Manifest::default(),
            ConfigFile {
                path: path.clone(),
                text: String::new(),
                revision: String::new(),
            },
            String::new(),
            String::new(),
        )
    } else {
        files::checked_private_file(&path, root)?;
        let id = files::file_id(&path.metadata()?)?;
        let file = files::read_config(&path, root)?;
        if files::file_id(&path.metadata()?)? != id {
            return Err(Error::new("conflict", "Reload the changed package.json"));
        }
        let manifest = serde_json::from_str(&file.text).map_err(|e| {
            Error::new(
                "packageJson",
                format!(
                    "Invalid package.json at line {}, column {}",
                    e.line(),
                    e.column()
                ),
            )
        })?;
        let mut hash = Sha256::new();
        hash.update(root.as_os_str().as_encoded_bytes());
        hash.update([0]);
        hash.update(&id);
        hash.update(file.revision.as_bytes());
        (manifest, file, format!("{:x}", hash.finalize()), id)
    };
    Ok((
        ProjectPackage {
            path,
            exists,
            session: 0,
            revision,
            identity,
            scripts: entries(manifest.scripts),
            dependencies: entries(manifest.dependencies),
            dev_dependencies: entries(manifest.dev_dependencies),
        },
        source,
    ))
}

pub(super) fn read(root: &Path) -> Result<ProjectPackage> {
    document(root).map(|(package, _)| package)
}
