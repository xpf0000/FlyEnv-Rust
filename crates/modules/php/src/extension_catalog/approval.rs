//! The renderer selects a row. Only the module can turn its current package
//! catalog entry into an approved action and an optional local file effect.
use super::*;
use flyenv_module_api::package_catalog::related::{Action, Change, Completed, Provider};
use flyenv_platform::version_cache::Fingerprint;
use std::{fs, io::ErrorKind, os::unix::fs::MetadataExt, path::Component};

pub(super) fn changed() -> Error {
    Error::new(
        "catalogChanged",
        "The selected PHP installation or extension has changed",
    )
}

struct Directory {
    path: PathBuf,
    parent: PathBuf,
    identity: (u64, u64),
}

impl Directory {
    fn capture(path: &Path) -> Result<Self> {
        // php-config may report a directory created only by the first install.
        let mut base = path;
        let mut missing = Vec::new();
        while matches!(base.symlink_metadata(),Err(e) if e.kind()==ErrorKind::NotFound) {
            let Some(Component::Normal(name)) = base.components().next_back() else {
                return Err(changed());
            };
            missing.push(name);
            base = base.parent().ok_or_else(changed)?;
        }
        let parent = base.canonicalize()?;
        let meta = fs::metadata(&parent)?;
        if !meta.is_dir() || parent.parent().is_none() {
            return Err(changed());
        }
        let mut path = parent.clone();
        path.extend(missing.into_iter().rev());
        Ok(Self {
            path,
            parent,
            identity: (meta.dev(), meta.ino()),
        })
    }

    fn check(&self) -> Result<()> {
        let meta = self.parent.symlink_metadata()?;
        if !meta.is_dir()
            || self.parent.canonicalize()? != self.parent
            || (meta.dev(), meta.ino()) != self.identity
        {
            return Err(changed());
        }
        Ok(())
    }
}

impl Provider for PhpModule {
    fn remove(&self, request: flyenv_module_api::package_catalog::related::Removal) -> Result<()> {
        self.remove_extension(request)
    }

    fn check_names(&self, bin: &Path, names: &[String]) -> Result<()> {
        let paths = self.paths(bin)?;
        if !related::in_active_cellar(bin)?
            || names.iter().any(|name| {
                let rows = parse(PackageSource::Brew, &paths.series, name);
                rows.len() != 1 || rows[0].lib_name != *name
            })
        {
            return Err(changed());
        }
        Ok(())
    }

    fn authorize(
        &self,
        bin: &Path,
        manager: &Path,
        source: PackageSource,
        name: &str,
        action: Action,
    ) -> Result<Change> {
        if source == PackageSource::Port && !matches!(action, Action::Install) {
            return Err(changed());
        }
        let catalog = self.extension_catalog(Query {
            bin: bin.into(),
            list: true,
        })?;
        if !matches!(
            (source, catalog.source),
            (PackageSource::Port, Source::Port) | (PackageSource::Brew, Source::Brew)
        ) || manager != Path::new(&catalog.manager_path)
        {
            return Err(changed());
        }
        let row = catalog
            .rows
            .into_iter()
            .find(|row| row.lib_name == name)
            .ok_or_else(changed)?;
        let program = bin.to_owned();
        let fp = Fingerprint::read(bin)?;
        let expected = fp.clone();
        let manager = manager.to_owned();
        let manager_fp = Fingerprint::read(&manager)?;
        let check = Box::new(move || {
            if Fingerprint::read(&program)? != fp || Fingerprint::read(&manager)? != manager_fp {
                return Err(changed());
            }
            Ok(())
        });
        if matches!(action, Action::Cleanup) {
            return Ok(Change {
                brew_install_trust: None,
                check,
                after_success: None,
            });
        }
        let config = config_for(&self.paths(bin)?.cli)?;
        let identity = Fingerprint::read(&config)?;
        let directory = Directory::capture(&self.configured_directory(bin)?)?;
        let present = directory.path.join(&row.soname).is_file();
        if matches!(action, Action::Install) && present {
            return Err(changed());
        }
        // An upgrade of a formula whose library wasn't in use at preview
        // must never re-enable it, even if the filesystem changes later.
        if matches!(action, Action::Upgrade) && !present {
            return Ok(Change {
                brew_install_trust: None,
                check,
                after_success: None,
            });
        }
        let port = if source == PackageSource::Port {
            let paths = self.paths(bin)?;
            // Loaded and the ini editor initialize the same per-bin files.
            let _guard = lock(&self.files)?;
            self.prepare(&paths)?;
            Some((self.owner.clone(), self.files.clone(), paths.ini))
        } else {
            None
        };
        let destination = directory.path.clone();
        let program = bin.to_owned();
        let validate = Arc::new(move || {
            if Fingerprint::read(&program)? != expected || Fingerprint::read(&config)? != identity {
                return Err(changed());
            }
            directory.check()
        });
        let before = validate.clone();
        Ok(Change {
            brew_install_trust: (source == PackageSource::Brew && matches!(action, Action::Install))
                .then_some(TAP),
            check: Box::new(move || {
                check()?;
                before()
            }),
            after_success: Some(Box::new(move |completed| {
                validate()?;
                match (completed, port) {
                    (Completed::Homebrew { prefix, cellar }, None) => {
                        extension_copy::copy(prefix, cellar, &row.lib_name, &destination)
                    }
                    (Completed::MacPorts, Some((owner, files, ini))) => {
                        let _guard = lock(&files)?;
                        if destination.canonicalize()? != destination
                            || !destination
                                .join(&row.soname)
                                .symlink_metadata()
                                .is_ok_and(|m| m.is_file())
                        {
                            return Err(Error::new(
                                "phpExtensionMissing",
                                "MacPorts did not install the expected extension library",
                            ));
                        }
                        extension_ini::enable(&owner, &ini, &row)
                    }
                    _ => Err(changed()),
                }
            })),
        })
    }
}
