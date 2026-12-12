//! Use the production project operations and route dispatcher; record the macOS command instead of launching it.
use flyenv_application::{AppContext, registry::ModuleRegistry};
use flyenv_core::language_projects::{
    LanguageProject, LanguageProjects, ProjectEditor, ProjectRuntime,
};
use flyenv_module_api::module::{ModuleManifest, ModuleOperation, SoftwareModule};
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};

struct Recorder<F> {
    projects: LanguageProjects,
    extra: Option<ProjectEditor>,
    dispatch: F,
}
impl<F> ProjectRuntime for Recorder<F> {
    fn project_editor(&self) -> Option<ProjectEditor> {
        self.extra
    }
    fn known(&self, _: &Path) -> Result<(String, PathBuf)> {
        Err(Error::new("selection", "System projects only"))
    }
    fn verify<'a>(&self, _: &'a LanguageProject) -> Result<&'a Path> {
        Err(Error::new("selection", "System projects only"))
    }
}
impl<F: Fn(Command) -> Result<()> + Send + Sync> SoftwareModule for Recorder<F> {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            type_flag: "fixture",
            capabilities: &["projectServices"],
        }
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        self.projects.operations_with_opener(self, &self.dispatch)
    }
}
pub fn app(
    root: &Path,
    extra: Option<ProjectEditor>,
    dispatch: impl Fn(Command) -> Result<()> + Send + Sync + 'static,
) -> AppContext {
    let owner = ManagedDirectory::open(root, "fixture").unwrap();
    owner.mark_initialized().unwrap();
    let provider = Arc::new(Recorder {
        projects: LanguageProjects::new(owner),
        extra,
        dispatch,
    });
    let mut registry = ModuleRegistry::default();
    registry
        .register(provider.manifest(), move || Ok(provider.clone()))
        .unwrap();
    AppContext::with_registry(root.into(), registry)
}
