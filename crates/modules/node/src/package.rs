//! Read the package manifest belonging to an existing Node project.
use flyenv_core::files;
use flyenv_shared::{Error, Result};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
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

pub(super) fn read(root: &Path) -> Result<ProjectPackage> {
    if root.canonicalize()? != root {
        return Err(Error::new(
            "ownership",
            "Registered project directory changed",
        ));
    }
    let path = root.join("package.json");
    let (exists, manifest) = if !path.is_symlink() && !path.try_exists()? {
        (false, Manifest::default())
    } else {
        let file = files::read_config(&path, root)?;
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
        (true, manifest)
    };
    Ok(ProjectPackage {
        path,
        exists,
        scripts: entries(manifest.scripts),
        dependencies: entries(manifest.dependencies),
        dev_dependencies: entries(manifest.dev_dependencies),
    })
}
