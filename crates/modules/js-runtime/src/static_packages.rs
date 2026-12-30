use super::{Runtime, releases::Publisher};
use flyenv_core::{
    download::{Progress, Transfer, github_release, managed_zip},
    language_projects::LanguageProjects,
};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider};
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use std::{
    path::Path,
    sync::{Arc, Mutex, atomic::Ordering},
    time::Duration,
};

type Bun = managed_zip::Packages<Publisher<true>>;
type Deno = managed_zip::Packages<Publisher<false>>;

enum Source {
    Bun(Bun),
    Deno(Deno),
}

pub(crate) struct Packages {
    owner: ManagedDirectory,
    source: Source,
    projects: Option<Arc<LanguageProjects>>,
    operation: Mutex<()>,
}

impl Packages {
    pub(crate) fn new(runtime: Runtime, owner: &ManagedDirectory) -> Self {
        Self {
            owner: ManagedDirectory {
                path: owner.path.clone(),
                lease: owner.lease.clone(),
            },
            source: match runtime {
                Runtime::Bun => Source::Bun(Bun::default()),
                Runtime::Deno => Source::Deno(Deno::default()),
            },
            projects: None,
            operation: Mutex::new(()),
        }
    }
    pub(crate) fn with_projects(mut self, projects: Arc<LanguageProjects>) -> Self {
        self.projects = Some(projects);
        self
    }
    pub(crate) fn revision(&self) -> u64 {
        let counter = match &self.source {
            Source::Bun(p) => &p.revision,
            Source::Deno(p) => &p.revision,
        };
        counter.load(Ordering::Acquire)
    }
    pub(crate) fn owned_bin(&self, bin: &Path) -> bool {
        let packages = self.owner.path.join("packages");
        match self.source {
            Source::Bun(_) => Bun::owned_bin(&packages, bin),
            Source::Deno(_) => Deno::owned_bin(&packages, bin),
        }
    }
    fn transfer(&self) -> &Transfer {
        match &self.source {
            Source::Bun(p) => &p.transfer,
            Source::Deno(p) => &p.transfer,
        }
    }
    pub(crate) fn shutdown(&self) -> Result<()> {
        self.transfer().shutdown(Duration::from_secs(5))
    }
}

impl VersionProvider for Packages {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        match &self.source {
            Source::Bun(p) => p.catalog(&self.owner),
            Source::Deno(p) => p.catalog(&self.owner),
        }
    }
    fn removal_identity(&self, version: &str) -> Result<Option<String>> {
        match &self.source {
            Source::Bun(p) => p.removal_identity(&self.owner, version),
            Source::Deno(p) => p.removal_identity(&self.owner, version),
        }
    }
    fn install(&self, version: &str) -> Result<Progress> {
        match &self.source {
            Source::Bun(p) => p.install(&self.owner, version),
            Source::Deno(p) => p.install(&self.owner, version),
        }
    }
    fn progress(&self) -> Result<Progress> {
        self.transfer().snapshot()
    }
    fn cancel(&self) -> Result<Progress> {
        self.transfer().cancel()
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
        let Some(token) = identity.filter(|s| !s.is_empty() && github_release::valid(version))
        else {
            return self.uninstall(version).map(|_| None);
        };
        let projects = self
            .projects
            .as_ref()
            .ok_or_else(|| Error::new("ownership", "Project registry unavailable"))?;
        let name = match self.source {
            Source::Bun(_) => Runtime::Bun.id(),
            Source::Deno(_) => Runtime::Deno.id(),
        };
        let bin = self
            .owner
            .path
            .join("packages")
            .join(format!("{name}-{version}"))
            .join(name);
        projects.with_runtime_idle(&bin, || match &self.source {
            Source::Bun(p) => p.remove(
                &self.owner,
                &self.operation,
                version,
                Some(token),
                |_, _| Ok(()),
            ),
            Source::Deno(p) => p.remove(
                &self.owner,
                &self.operation,
                version,
                Some(token),
                |_, _| Ok(()),
            ),
        })
    }
}
