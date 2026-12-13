//! Managed archives share ownership and version binding with the project runner.
use flyenv_core::{
    download::{
        Progress,
        managed_zip::{Packages, Publisher},
    },
    language_projects::LanguageProjects,
};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider};
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use std::{
    path::Path,
    sync::{Arc, Mutex, atomic::Ordering},
    time::Duration,
};

pub(super) trait Archive: VersionProvider {
    fn owns(&self, root: &Path, bin: &Path) -> bool;
    fn revision(&self) -> u64;
    fn shutdown(&self) -> Result<()>;
}

struct Toolchain<P: Publisher> {
    owner: ManagedDirectory,
    projects: Arc<LanguageProjects>,
    packages: Packages<P>,
    operation: Mutex<()>,
}

pub(super) fn create<P: Publisher>(
    owner: ManagedDirectory,
    projects: &Arc<LanguageProjects>,
) -> Box<dyn Archive> {
    Box::new(Toolchain::<P> {
        owner,
        projects: Arc::clone(projects),
        packages: Packages::default(),
        operation: Mutex::new(()),
    })
}

impl<P: Publisher> Archive for Toolchain<P> {
    fn owns(&self, root: &Path, bin: &Path) -> bool {
        Packages::<P>::owned_bin(root, bin)
    }
    fn revision(&self) -> u64 {
        self.packages.revision.load(Ordering::Acquire)
    }
    fn shutdown(&self) -> Result<()> {
        self.packages.transfer.shutdown(Duration::from_secs(5))
    }
}

impl<P: Publisher> VersionProvider for Toolchain<P> {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        self.packages.catalog(&self.owner)
    }
    fn install(&self, version: &str) -> Result<Progress> {
        self.packages.install(&self.owner, version)
    }
    fn progress(&self) -> Result<Progress> {
        self.packages.transfer.snapshot()
    }
    fn cancel(&self) -> Result<Progress> {
        self.packages.transfer.cancel()
    }
    fn requires_delete_phrase(&self) -> bool {
        true
    }
    fn uninstall(&self, _: &str) -> Result<()> {
        Err(Error::new(
            "ownership",
            "Confirm the selected runtime before removal",
        ))
    }
    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let Some(token) = identity.filter(|s| !s.is_empty() && P::valid(version)) else {
            return self.uninstall(version).map(|_| None);
        };
        let bin = self
            .owner
            .path
            .join(P::DIRECTORY)
            .join(P::dirname(version))
            .join(P::EXECUTABLE);
        self.projects.with_runtime_idle(&bin, || {
            self.packages.remove(
                &self.owner,
                &self.operation,
                version,
                Some(token),
                |_, _| Ok(()),
            )
        })
    }
}
