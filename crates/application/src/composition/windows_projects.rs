//! Windows command and project consumers of the single privilege coordinator.
//! Registering a project source does not start the helper or touch profiles.
use crate::registry::ModuleRegistry;
use flyenv_core::{
    language_projects::{ProjectEntitlement, StartShell},
    windows_installations::{Commands, ProjectSource, Projects, Source},
};
use flyenv_interpreters::windows::{
    DotNet, Erlang, Flutter, Perl, RoadRunner, Ruby, Rust, SwooleCli, Zig,
};
use flyenv_js_runtime::windows::{Bun, Deno};
use flyenv_platform::version_cache::VersionCache;
use flyenv_shared::Result;
use std::{path::Path, sync::Arc};

struct Providers<'a> {
    registry: &'a mut ModuleRegistry,
    root: &'a Path,
    cache: &'a Arc<VersionCache>,
    entitlement: &'a ProjectEntitlement,
    shell: &'a Option<StartShell>,
}

impl Providers<'_> {
    fn commands<S: Source>(&mut self) -> Result<()> {
        let root = self.root.to_owned();
        let cache = Arc::clone(self.cache);
        self.registry.register(S::MODULE, move || {
            Ok(Arc::new(
                Commands::<S>::new(&root, cache.clone())?.with_desktop_preferences(),
            ))
        })
    }
    fn projects<S: ProjectSource>(&mut self) -> Result<()> {
        let root = self.root.to_owned();
        let cache = Arc::clone(self.cache);
        let entitlement = Arc::clone(self.entitlement);
        let shell = self.shell.clone();
        self.registry.register(S::MODULE, move || {
            Ok(Arc::new(
                Projects::<S>::new(&root, cache.clone(), entitlement.clone())?
                    .with_desktop_preferences()
                    .with_windows_shell(shell.clone()),
            ))
        })
    }
}

pub(super) fn register(
    registry: &mut ModuleRegistry,
    root: &Path,
    cache: &Arc<VersionCache>,
    entitlement: &ProjectEntitlement,
    shell: &Option<StartShell>,
    php_files: Option<flyenv_php::windows::FileAccess>,
) -> Result<()> {
    let mut providers = Providers {
        registry,
        root,
        cache,
        entitlement,
        shell,
    };
    providers.commands::<flyenv_composer::windows::Composer>()?;
    providers.commands::<flyenv_gradle::windows::Gradle>()?;
    {
        let root = root.to_owned();
        let cache = cache.clone();
        let entitlement = entitlement.clone();
        let shell = shell.clone();
        providers
            .registry
            .register(flyenv_php::windows::Php::MODULE, move || {
                let projects = Projects::<flyenv_php::windows::Php>::new(
                    &root,
                    cache.clone(),
                    entitlement.clone(),
                )?
                .with_windows_shell(shell.clone());
                Ok(Arc::new(flyenv_php::windows::PhpModule::new(
                    projects,
                    php_files.clone(),
                )))
            })?;
    }
    providers.projects::<Erlang>()?;
    providers.projects::<Bun>()?;
    providers.projects::<Deno>()?;
    providers.projects::<DotNet>()?;
    providers.projects::<Perl>()?;
    providers.projects::<Ruby>()?;
    providers.projects::<Rust>()?;
    providers.projects::<Zig>()?;
    providers.projects::<RoadRunner>()?;
    providers.projects::<SwooleCli>()?;
    providers.projects::<Flutter>()
}
