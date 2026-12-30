//! PluginManager keeps packages, installation records and dedicated worker data
//! beside Server.BaseDir. Native preferences still belong to Electron userData.
use super::{Anchor, DIR, changed, io, protection::Protector};
use flyenv_platform::paths::{ServerPaths, is_account_default_root};
use flyenv_shared::{Error, Result, lock};
use rustix::fs::{Mode, mkdirat, open, openat};
use std::{
    path::{Component, Path},
    sync::Arc,
};

#[derive(Clone)]
pub(super) enum Location {
    Private,
    NativeProfile,
    RunPath(Option<Arc<Protector>>),
    Unavailable(Error),
}

impl super::Scope {
    pub(in crate::plugins) fn desktop_installation(&self) -> bool {
        matches!(self.desktop, Location::RunPath(_) | Location::NativeProfile)
    }
}

#[cfg(test)]
impl crate::plugins::Catalog {
    pub(in crate::plugins) fn test_desktop(profile: &Path, run: &Path) -> Self {
        Self::with_anchor(profile, Anchor::select(profile, run))
    }
}
impl Anchor {
    pub(in crate::plugins) fn desktop_installation(&self) -> bool {
        !matches!(self.desktop, Location::Private)
    }

    pub(in crate::plugins) fn stage_install(&self) -> Result<tempfile::TempDir> {
        self.prepare_write()?;
        self.stage()
    }

    pub(in crate::plugins) fn path(&self) -> &Path {
        &self.path
    }

    pub(in crate::plugins) fn for_profile(profile: &Path) -> Self {
        match ServerPaths::for_profile(profile) {
            Ok(Some(paths)) => {
                let mut root = Self::select(profile, &paths.run);
                if let Location::RunPath(protection) = &mut root.desktop
                    && is_account_default_root(profile)
                    && ["FLYENV_DATA_ROOT", "PORTABLE_EXECUTABLE_DIR"]
                        .iter()
                        .all(|key| std::env::var_os(key).is_none_or(|v| v.is_empty()))
                {
                    *protection = Some(Arc::new(Protector::account()));
                }
                root
            }
            Ok(None) => Self::new(profile),
            Err(error) => Self {
                desktop: Location::Unavailable(error.into()),
                ..Self::new(profile)
            },
        }
    }

    fn select(profile: &Path, run: &Path) -> Self {
        let mut shared = Self::new(run);
        // A damaged or inaccessible original catalog is never an empty one.
        // Keep older native-only installations intact. Do not combine roots.
        if profile != run && matches!(shared.has_data(), Ok(false)) {
            let private = Self::new(profile);
            if !matches!(private.has_data(), Ok(false)) {
                return Self {
                    desktop: Location::NativeProfile,
                    ..private
                };
            }
        }
        shared.desktop = Location::RunPath(None);
        shared
    }

    fn has_data(&self) -> Result<bool> {
        self.inspect(|dir| {
            for file in ["plugins.json", ".plugin-install-secret"] {
                if dir.exists(Path::new(file))? {
                    return Ok(true);
                }
            }
            // The old host creates an empty plugins directory even before
            // the first install. Only a populated directory claims the root.
            for folder in ["plugins", "plugin-data"] {
                let path = Path::new(folder);
                if dir.exists(path)? && !dir.folders(path)?.is_empty() {
                    return Ok(true);
                }
            }
            Ok(false)
        })
    }

    // Only an explicit first installation or source addition may create a
    // missing RunPath. Never recreate a previously bound root after removal.
    pub(in crate::plugins) fn prepare_write(&self) -> Result<()> {
        if !matches!(self.desktop, Location::RunPath(_)) {
            return Ok(());
        }
        let mut identity = lock(&self.identity)?;
        if identity.is_some() {
            return Ok(());
        }
        let mut dir = open("/", DIR, Mode::empty()).map_err(io)?;
        for part in self
            .path
            .strip_prefix("/")
            .map_err(|_| changed())?
            .components()
        {
            let Component::Normal(name) = part else {
                return Err(changed());
            };
            dir = match openat(&dir, name, DIR, Mode::empty()) {
                Ok(child) => child,
                Err(rustix::io::Errno::NOENT) => {
                    match mkdirat(&dir, name, Mode::RWXU) {
                        Ok(()) | Err(rustix::io::Errno::EXIST) => (),
                        Err(error) => return Err(io(error)),
                    }
                    openat(&dir, name, DIR, Mode::empty()).map_err(io)?
                }
                Err(error) => return Err(io(error)),
            };
        }
        *identity = Some(dir.into());
        Ok(())
    }
}

#[cfg(test)]
mod tests;
