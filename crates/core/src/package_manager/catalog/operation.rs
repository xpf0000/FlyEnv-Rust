//! A package operation accepts a catalog identity. Only the registered provider can name a tap or declare formula families.
use super::{CatalogSpec, PackageSource, Reader, brew, locate, port};
use crate::package_manager::homebrew::Prepared;
use crate::package_manager::homebrew::{Admission, Confirmation, HomebrewCoordinator};
use flyenv_module_api::package_catalog::{CatalogChange as Change, CatalogTarget as Target};
use flyenv_shared::{Error, Result};
use flyenv_terminal::{CommandSpec, Opened, Program, SessionOptions, TerminalManager};
use std::{
    path::Path,
    time::{Duration, Instant},
};

pub(super) fn program(
    source: PackageSource,
    bin: &Path,
) -> Result<flyenv_module_api::package_catalog::CatalogProgram> {
    Ok(flyenv_module_api::package_catalog::CatalogProgram {
        path: bin
            .to_str()
            .ok_or_else(|| Error::new("managerFailed", "Cannot display the package manager path"))?
            .into(),
        elevated: source == PackageSource::Port && bin == Path::new("/opt/local/bin/port"),
    })
}

fn command(target: &Target, spec: &CatalogSpec) -> Result<Prepared> {
    let bin = locate(target.source, false)?
        .ok_or_else(|| Error::new("managerMissing", "Manager executable not found"))?;
    command_at(target, spec, &bin)
}

fn command_at(target: &Target, spec: &CatalogSpec, bin: &Path) -> Result<Prepared> {
    if !spec.supports(target.source) {
        return Err(Error::new(
            "unsupported_capability",
            "This module does not support the package source",
        ));
    }
    let program = program(target.source, bin)?;
    if target
        .manager_path
        .as_ref()
        .is_some_and(|expected| expected != &program.path)
    {
        return Err(Error::new(
            "catalogChanged",
            "The package manager path changed. Refresh the catalog.",
        ));
    }
    let reader = Reader {
        bin,
        deadline: Instant::now() + Duration::from_secs(25),
        notices: Default::default(),
    };
    let path = bin.to_owned();
    let args = if target.action == Change::Trust {
        if target.source != PackageSource::Brew
            || target.manager_path.is_none()
            || !target.version.is_empty()
            || spec.official_brew.is_none()
            || spec.brew_lookup != flyenv_module_api::package_catalog::BrewLookup::Versioned
            || !brew::allowed(&target.name, spec)
        {
            return Err(Error::new("argument", "Invalid formula trust request"));
        }
        // Only a freshly discovered restricted row is eligible. Never trust a whole tap.
        let catalog = brew::catalog(spec, &reader)?;
        let row = catalog
            .rows
            .into_iter()
            .find(|row| {
                row.name == target.name && !row.installation_known && row.version.is_empty()
            })
            .ok_or_else(|| Error::new("catalogChanged", "Formula no longer requires trust"))?;
        vec!["trust".into(), "--formula".into(), row.name]
    } else if target.action == Change::Tap {
        let official = spec
            .official_brew
            .ok_or_else(|| Error::new("argument", "No official tap declared"))?;
        if target.source != PackageSource::Brew
            || target.name != official.tap
            || !target.version.is_empty()
        {
            return Err(Error::new("argument", "Unknown catalog tap"));
        }
        if reader
            .read(&["tap"])?
            .lines()
            .any(|s| s.trim() == official.tap)
        {
            return Err(Error::new("catalogChanged", "The tap is already installed"));
        }
        vec!["tap".into(), official.tap.into()]
    } else {
        let catalog = match target.source {
            PackageSource::Brew => brew::catalog(spec, &reader),
            PackageSource::Port => port::catalog(spec, &reader),
        }?;
        let row = catalog
            .rows
            .iter()
            .find(|row| {
                row.name == target.name && row.version == target.version && row.installation_known
            })
            .ok_or_else(|| {
                Error::new(
                    "catalogChanged",
                    "The requested catalog row is no longer available",
                )
            })?;
        if row.conflicting_formula.is_some()
            || (target.action == Change::Install) != row.installed.is_empty()
        {
            return Err(Error::new(
                "catalogChanged",
                "The package installation has changed",
            ));
        }
        let verb = if target.action == Change::Install {
            "install"
        } else {
            "uninstall"
        };
        #[cfg(target_os = "macos")]
        if target.source == PackageSource::Brew {
            let (mut command, mut scope) =
                super::installation::formula_command(Some(bin), verb, &row.name, None)?;
            if spec.brew_lookup
                == flyenv_module_api::package_catalog::BrewLookup::IndependentVersions
                && let Some(installation) = &mut scope
            {
                // Do not upgrade installed dependents as a side effect of an independent install.
                command
                    .env
                    .insert("HOMEBREW_NO_INSTALLED_DEPENDENTS_CHECK".into(), "1".into());
                installation.allow_siblings(
                    &row.name,
                    catalog
                        .rows
                        .iter()
                        .filter(|sibling| {
                            sibling.installation_known && !sibling.installed.is_empty()
                        })
                        .map(|sibling| sibling.name.as_str()),
                );
            }
            return Ok((command, scope));
        }
        match target.source {
            PackageSource::Brew => vec![verb.into(), row.name.clone()],
            PackageSource::Port => {
                return Ok((
                    port_command(
                        bin,
                        verb,
                        &row.name,
                        row.port_install_option.as_deref(),
                        &row.companions,
                    )?,
                    None,
                ));
            }
        }
    };
    flyenv_platform::command::check_active()?;
    Ok((
        CommandSpec {
            program: Program::Executable { path, args },
            ..Default::default()
        },
        None,
    ))
}

// The provider supplies verified port identifiers, never a shell command.
pub(crate) fn port_command(
    bin: &Path,
    verb: &str,
    name: &str,
    option: Option<&str>,
    companions: &[String],
) -> Result<CommandSpec> {
    let program = program(PackageSource::Port, bin)?;
    // Only the system prefix uses sudo on the interactive PTY.
    let mut args = vec![
        "-c".into(),
        include_str!("port-change.sh").into(),
        "port-change".into(),
        program.path,
        verb.into(),
        if program.elevated { "system" } else { "user" }.into(),
        option.unwrap_or_default().into(),
        name.into(),
    ];
    args.extend(companions.iter().cloned());
    flyenv_platform::command::check_active()?;
    Ok(CommandSpec {
        program: Program::Executable {
            path: "/bin/sh".into(),
            args,
        },
        ..Default::default()
    })
}

impl HomebrewCoordinator {
    pub fn open_catalog(
        &self,
        terminals: &TerminalManager,
        options: SessionOptions,
        spec: &CatalogSpec,
        target: &Target,
        confirmation: Confirmation,
    ) -> Result<Opened> {
        if !spec.row_actions {
            return Err(Error::new(
                "unsupported_capability",
                "Catalog operations were not registered",
            ));
        }
        let owner = format!(
            "catalog:{:?}:{:?}:{}:{}",
            target.source, target.action, target.name, target.version
        );
        self.admit(
            terminals,
            options,
            &owner,
            Admission::Change,
            confirmation,
            || command(target, spec),
        )
    }
}
