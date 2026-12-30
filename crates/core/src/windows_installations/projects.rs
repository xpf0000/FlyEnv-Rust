//! Language registration and command selection share one discovery result.
//! Never resolve a supplied executable from PATH during a privileged resume.
use super::{Commands, Source};
use crate::language_projects::{
    LanguageProject, LanguageProjects, ProjectEditor, ProjectEntitlement, ProjectRuntime,
};
use flyenv_module_api::{
    module::{
        ConfigProvider, InstallationProvider, LogProvider, ModuleManifest, ModuleOperation,
        SoftwareModule,
    },
    preferences::VersionPreferencesProvider,
    service::{Installation, ServiceStatus},
};
use flyenv_platform::version_cache::{Fingerprint, VersionCache};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

pub const fn project_manifest(type_flag: &'static str) -> ModuleManifest {
    ModuleManifest {
        type_flag,
        capabilities: &["installations", "projectServices", "config", "logs"],
    }
}

pub trait ProjectSource: Source + Default {
    fn prepare(projects: LanguageProjects) -> LanguageProjects {
        projects
    }

    fn editor() -> Option<ProjectEditor> {
        None
    }

    fn check_binding(_cache: &VersionCache, _item: &Installation, _bin: &Path) -> Result<()> {
        Ok(())
    }

    fn save(
        _projects: &LanguageProjects,
        _project: &LanguageProject,
        _full: bool,
        _revision: Option<&str>,
    ) -> Result<()> {
        Ok(())
    }

    fn operations(_module: &Projects<Self>) -> Vec<ModuleOperation<'_>> {
        Vec::new()
    }
}

pub struct Projects<S> {
    commands: Commands<S>,
    pub workspace: LanguageProjects,
    pub source: S,
}

impl<S: ProjectSource> Projects<S> {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        entitlement: ProjectEntitlement,
    ) -> Result<Self> {
        let commands = Commands::<S>::new(root, cache)?;
        let owner = ManagedDirectory {
            path: commands.owner.path.clone(),
            lease: Arc::clone(&commands.owner.lease),
        };
        Ok(Self {
            commands,
            workspace: S::prepare(LanguageProjects::with_entitlement(owner, entitlement)),
            source: S::default(),
        })
    }

    pub fn with_desktop_preferences(mut self) -> Self {
        self.commands = self.commands.with_desktop_preferences();
        self
    }

    #[cfg(windows)]
    pub fn with_windows_shell(
        mut self,
        install: Option<crate::language_projects::StartShell>,
    ) -> Self {
        self.workspace.set_windows_shell(install);
        self
    }

    pub fn discover(&self) -> Result<Vec<Installation>> {
        self.commands.scan(&self.commands.get_preferences()?.dirs)
    }

    /// Resolve an installation action by its service row. A CGI installation
    /// can have its own configuration even if it has no CLI companion.
    pub fn installed_row(&self, matches: impl Fn(&Installation) -> bool) -> Result<Installation> {
        let entry = lock(&self.commands.verified)?
            .values()
            .find(|entry| matches(&entry.row))
            .cloned()
            .ok_or_else(|| Error::new("superseded", "Installation is no longer verified"))?;
        let bin = &entry.row.bin;
        if bin.canonicalize()?.as_path() != bin
            || Fingerprint::read(bin)? != entry.identity
            || S::dependencies(bin)? != entry.dependencies
        {
            return Err(Error::new(
                "superseded",
                "The installation changed. Scan again",
            ));
        }
        Ok(entry.row)
    }

    pub fn owner(&self) -> &ManagedDirectory {
        &self.commands.owner
    }

    fn binding(&self, bin: &Path) -> Result<Option<super::Verified>> {
        let bindings = lock(&self.commands.verified)?;
        Ok(bindings
            .values()
            .find(|entry| S::command(&entry.row) == Some(bin))
            .cloned())
    }
}

impl<S: ProjectSource> ProjectRuntime for Projects<S> {
    fn project_editor(&self) -> Option<ProjectEditor> {
        S::editor()
    }

    fn known(&self, bin: &Path) -> Result<(String, PathBuf)> {
        let changed = || {
            Error::new(
                "selection",
                "The runtime changed. Refresh the installation list",
            )
        };
        let entry = self.binding(bin)?.ok_or_else(changed)?;
        let item = &entry.row;
        let intact = || {
            item.bin.canonicalize().ok().as_deref() == Some(item.bin.as_path())
                && S::dependencies(&item.bin).is_ok_and(|files| files == entry.dependencies)
                && Fingerprint::read(&item.bin).ok().as_ref() == Some(&entry.identity)
                && (item.bin == bin
                    || (entry.companion.is_some()
                        && entry.companion.as_ref() != Some(&entry.identity)
                        && bin.canonicalize().ok().as_deref() == Some(bin)
                        && Fingerprint::read(bin).ok() == entry.companion))
        };
        if !intact() {
            return Err(changed());
        }
        S::check_binding(&self.commands.cache, item, bin)?;
        if !intact()
            || self.binding(bin)?.is_none_or(|current| {
                current.identity != entry.identity
                    || current.dependencies != entry.dependencies
                    || current.companion != entry.companion
                    || current.row.version != item.version
                    || current.row.install_dir != item.install_dir
            })
        {
            return Err(changed());
        }
        Ok((item.version.clone(), item.install_dir.clone()))
    }

    fn verify<'a>(&self, project: &'a LanguageProject) -> Result<&'a Path> {
        let bin = Path::new(&project.bin_bin);
        if self.binding(bin)?.is_none() {
            self.discover()?;
        }
        let (version, dir) = self.known(bin)?;
        if version != project.bin_version || dir != Path::new(&project.bin_path) {
            return Err(Error::new(
                "selection",
                "Select the installed runtime again",
            ));
        }
        Ok(bin)
    }

    fn save_project_config(
        &self,
        project: &LanguageProject,
        full: bool,
        revision: Option<&str>,
    ) -> Result<()> {
        S::save(&self.workspace, project, full, revision)
    }
}

impl<S: ProjectSource> SoftwareModule for Projects<S> {
    fn manifest(&self) -> ModuleManifest {
        S::MODULE
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(&self.commands)
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(&self.commands)
    }
    fn picked_project_file(
        &self,
        project: &Path,
        kind: &str,
        path: &Path,
    ) -> Result<(PathBuf, String)> {
        self.workspace.accept_picked_file(project, kind, path)
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(&self.workspace)
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(&self.workspace)
    }
    fn shutdown(&self) -> Result<()> {
        self.workspace.shutdown()
    }
    fn owned_project_statuses(&self) -> Result<Vec<ServiceStatus>> {
        self.workspace.owned_statuses()
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        let mut operations = self.workspace.operations(self);
        operations.extend(S::operations(self));
        operations
    }
}
