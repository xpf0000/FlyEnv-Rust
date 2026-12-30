//! Only the native folder picker can bind a base to an installation.
//! Keep receipts in the app root, including for existing user-owned trees.
use super::*;
use flyenv_shared::{Error, preferences};
use serde::{Deserialize, Serialize};
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

const REGISTRY: &str = "bases.json";
const DIRS: [&str; 5] = ["conf", "webapps", "logs", "work", "temp"];
type Registry = BTreeMap<PathBuf, Identity>;

#[derive(Serialize, Deserialize, PartialEq, Hash)]
pub(super) struct Identity {
    path: PathBuf,
    directories: Vec<(u64, u64)>,
}

fn changed() -> Error {
    Error::new(
        "ownership",
        "The selected CATALINA_BASE or one of its directories changed",
    )
}

pub(super) fn directory(path: &Path) -> Result<(u64, u64)> {
    if !path.is_absolute() || path.canonicalize()? != path {
        return Err(changed());
    }
    let info = path.symlink_metadata()?;
    if !info.is_dir() {
        return Err(changed());
    }
    #[cfg(unix)]
    return Ok((info.dev(), info.ino()));
    #[cfg(windows)]
    Ok(flyenv_platform::windows_private::directory_index(path)?)
}

impl Identity {
    pub(super) fn capture(path: &Path) -> Result<Self> {
        let mut directories = vec![directory(path)?];
        for name in DIRS {
            directories.push(directory(&path.join(name))?);
        }
        Ok(Self {
            path: path.into(),
            directories,
        })
    }

    pub(super) fn verify(&self) -> Result<()> {
        if Self::capture(&self.path)? != *self {
            return Err(changed());
        }
        Ok(())
    }
}

impl TomcatModule {
    fn choices(&self) -> Result<Registry> {
        let root = &self.owner.path;
        let file = root.join(REGISTRY);
        if file.is_symlink() || file.try_exists()? {
            flyenv_core::files::checked_private_file(&file, root)?;
        }
        preferences::read(root, REGISTRY).map_err(|e| Error::new("ownership", e))
    }

    pub(super) fn chosen(&self, bin: &Path) -> Result<Option<PathBuf>> {
        self.choices()?
            .remove(bin)
            .map(|identity| {
                identity.verify()?;
                Ok(identity.path)
            })
            .transpose()
    }

    // The package operation lock excludes concurrent folder grants.
    #[cfg(any(unix, test))]
    pub(super) fn protect_bases(&self, package: &Path) -> Result<()> {
        let overlaps = |path: &Path| path.starts_with(package) || package.starts_with(path);
        if self
            .choices()?
            .values()
            .any(|choice| overlaps(&choice.path))
            || lock(&self.active)?
                .as_ref()
                .is_some_and(|plan| overlaps(&plan.profile))
        {
            return Err(Error::new(
                "ownership",
                "This installation overlaps a Tomcat data directory",
            ));
        }
        Ok(())
    }

    pub(super) fn bind_base(&self, bin: &Path, picked: &Path) -> Result<PathBuf> {
        let _operation = lock(&self.operation)?;
        let _files = lock(&self.files)?;
        let install = self.distribution(bin)?;
        let root = picked.canonicalize()?;
        if picked.is_symlink() || root.parent().is_none() {
            return Err(changed());
        }
        let mut choices = self.choices()?;
        let major = install.version.split('.').next().unwrap_or_default();
        let default = self
            .owner
            .path
            .join("profiles")
            .join(format!("tomcat{major}"));
        if root == default {
            self.private_base(&install)?;
            choices.remove(bin);
            if self
                .owner
                .path
                .parent()
                .is_some_and(flyenv_platform::paths::is_desktop_profile)
            {
                choices.insert(bin.into(), Identity::capture(&root)?);
            }
        } else {
            if root.starts_with(&self.owner.path)
                || self.owner.path.starts_with(&root)
                || root.starts_with(&install.home)
                || install.home.starts_with(&root)
            {
                return Err(changed());
            }
            let before = directory(&root)?;
            for name in DIRS {
                let path = root.join(name);
                if path.is_symlink() || path.try_exists()? {
                    directory(&path)?;
                }
            }
            let server = root.join("conf/server.xml");
            if server.is_symlink() || server.try_exists()? {
                flyenv_core::files::checked_private_file(&server, &root)?;
            } else {
                self.initialize_conf(&install, &root)?;
            }
            for name in DIRS {
                let path = root.join(name);
                if !path.try_exists()? {
                    fs::create_dir(path)?;
                }
            }
            let identity = Identity::capture(&root)?;
            if identity.directories.first() != Some(&before) {
                return Err(changed());
            }
            choices.insert(bin.into(), identity);
        }
        preferences::write(&self.owner.path, REGISTRY, choices).map_err(|e| Error::new("io", e))?;
        Ok(root)
    }
}

#[test]
fn never_remove_an_installation_containing_another_versions_base() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let module = TomcatModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Arc::default(),
    )?;
    let app = root.join("app/static-tomcat-10.1.63");
    let base = app.join("my-base");
    for name in DIRS {
        fs::create_dir_all(base.join(name))?;
    }
    let bin = root.join("app/static-tomcat-9.0.120/bin/catalina.sh");
    let choices = Registry::from([(bin, Identity::capture(&base)?)]);
    preferences::write(&module.owner.path, REGISTRY, choices).unwrap();
    assert!(module.protect_bases(&app).is_err());
    assert!(module.protect_bases(&base).is_err());
    module.protect_bases(&root.join("app/static-tomcat-11.0.30"))
}
