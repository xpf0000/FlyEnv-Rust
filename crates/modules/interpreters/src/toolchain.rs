//! Managed archives share ownership and version binding with the project runner.
use super::{InterpreterModule, zig_release::Zig};
use flyenv_core::download::{
    Progress,
    managed_zip::{Packages, Publisher},
};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider};
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use std::{path::Path, sync::Mutex};

pub(super) struct Toolchain<P: Publisher> {
    owner: ManagedDirectory,
    pub(super) packages: Packages<P>,
    operation: Mutex<()>,
}

impl<P: Publisher> Toolchain<P> {
    pub(super) fn new(owner: &ManagedDirectory) -> Self {
        Self {
            owner: ManagedDirectory {
                path: owner.path.clone(),
                lease: owner.lease.clone(),
            },
            packages: Packages::default(),
            operation: Mutex::new(()),
        }
    }
    pub(super) fn owns(&self, root: &Path, bin: &Path) -> bool {
        Packages::<P>::owned_bin(root, bin)
    }
}

impl InterpreterModule {
    fn toolchain(&self) -> Result<&Toolchain<Zig>> {
        self.archive
            .as_ref()
            .ok_or_else(|| Error::new("unsupported", "No managed downloads for this runtime"))
    }
}

impl VersionProvider for InterpreterModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        let a = self.toolchain()?;
        a.packages.catalog(&a.owner)
    }
    fn install(&self, version: &str) -> Result<Progress> {
        let a = self.toolchain()?;
        a.packages.install(&a.owner, version)
    }
    fn progress(&self) -> Result<Progress> {
        self.toolchain()?.packages.transfer.snapshot()
    }
    fn cancel(&self) -> Result<Progress> {
        self.toolchain()?.packages.transfer.cancel()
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
        let a = self.toolchain()?;
        let Some(token) = identity.filter(|s| !s.is_empty() && Zig::valid(version)) else {
            return self.uninstall(version).map(|_| None);
        };
        let bin = a
            .owner
            .path
            .join(Zig::DIRECTORY)
            .join(Zig::dirname(version))
            .join(Zig::EXECUTABLE);
        self.projects.with_runtime_idle(&bin, || {
            a.packages
                .remove(&a.owner, &a.operation, version, Some(token), |_, _| Ok(()))
        })
    }
}
