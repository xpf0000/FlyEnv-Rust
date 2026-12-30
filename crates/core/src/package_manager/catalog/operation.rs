//! A package operation accepts a catalog identity. Only the registered provider can name a tap or declare formula families.
use super::{CatalogSpec, PackageSource, Reader, brew, locate, port};
use crate::package_manager::homebrew::Prepared;
use crate::package_manager::homebrew::{Admission, Confirmation, HomebrewCoordinator};
use flyenv_module_api::package_catalog::{CatalogChange as Change, CatalogTarget as Target};
use flyenv_shared::{Error, Result};
use flyenv_terminal::{
    CommandSpec, Opened, Program, SessionOptions, TerminalManager, display_command_argument,
};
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
    if target.action == Change::Trust {
        if target.source != PackageSource::Brew
            || target.manager_path.is_none()
            || !target.version.is_empty()
            || !brew::repairable(&target.name, spec)
        {
            return Err(Error::new("argument", "Invalid formula trust request"));
        }
        return executable(
            bin,
            vec!["trust".into(), "--formula".into(), target.name.clone()],
        );
    }
    // Homebrew row actions already come from the mounted catalog. Execute the
    // requested formula directly instead of re-reading the catalog when the
    // terminal opens. This keeps the version-page operation immediate and
    // leaves the package manager responsible for the final validation.
    #[cfg(target_os = "macos")]
    if target.source == PackageSource::Brew
        && matches!(target.action, Change::Install | Change::Uninstall)
    {
        if target.name.is_empty()
            || target.name.starts_with('-')
            || !target.name.split('/').all(|part| {
                !part.is_empty()
                    && part.bytes().all(|byte| {
                        byte.is_ascii_alphanumeric()
                            || matches!(byte, b'.' | b'+' | b'_' | b'-' | b'@')
                    })
            })
        {
            return Err(Error::new("argument", "Invalid formula name"));
        }
        let verb = if target.action == Change::Install {
            "install"
        } else {
            "uninstall"
        };
        return super::installation::formula_command(Some(bin), verb, &target.name, None);
    }
    let reader = Reader {
        bin,
        deadline: Instant::now() + Duration::from_secs(25),
        notices: Default::default(),
    };
    let args = if target.action == Change::Tap {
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
        let command = match spec.brew_lookup {
            flyenv_module_api::package_catalog::BrewLookup::TappedVersions { tap_command } => {
                tap_command
            }
            _ => official.tap,
        };
        vec!["tap".into(), command.into()]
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
    executable(bin, args)
}

fn executable(bin: &Path, args: Vec<String>) -> Result<Prepared> {
    flyenv_platform::command::check_active()?;
    Ok((
        CommandSpec {
            program: Program::EchoExecutable {
                path: bin.to_owned(),
                args,
            },
            env: crate::download::package_environment(PackageSource::Brew),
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
    let display_port = if program.elevated {
        "/usr/bin/sudo /opt/local/bin/port".into()
    } else {
        display_command_argument(&program.path)
    };
    let mut args = vec![
        "-c".into(),
        include_str!("port-change.sh").into(),
        "port-change".into(),
        program.path,
        verb.into(),
        if program.elevated { "system" } else { "user" }.into(),
        option.unwrap_or_default().into(),
        display_port,
        name.into(),
    ];
    args.extend(companions.iter().cloned());
    flyenv_platform::command::check_active()?;
    Ok(CommandSpec {
        program: Program::Executable {
            path: "/bin/sh".into(),
            args,
        },
        env: crate::download::package_environment(PackageSource::Port),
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
            match target.source {
                PackageSource::Brew => Admission::Change,
                PackageSource::Port => Admission::PortChange,
            },
            confirmation,
            || command(target, spec),
        )
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{os::unix::fs::PermissionsExt, process::Command};

    #[test]
    fn port_echoes_each_command_before_its_output() {
        let directory = tempfile::tempdir().unwrap();
        let port = directory.path().join("custom prefix/port");
        std::fs::create_dir(port.parent().unwrap()).unwrap();
        std::fs::write(
            &port,
            "#!/bin/sh\nif [ \"$1\" = clean ]; then printf 'Password:\\n'; fi\nprintf 'output: %s\\n' \"$*\"\n",
        )
        .unwrap();
        std::fs::set_permissions(&port, std::fs::Permissions::from_mode(0o700)).unwrap();
        let command = port_command(
            &port,
            "install",
            "php56",
            Some("configure.compiler=macports-clang-10"),
            &["php56-fpm".into()],
        )
        .unwrap();
        let Program::Executable { path, args } = command.program else {
            panic!("expected the MacPorts runner");
        };
        let result = Command::new(path).args(args).output().unwrap();
        assert!(result.status.success());
        let prefix = format!("'{}'", port.display());
        assert_eq!(
            String::from_utf8(result.stdout).unwrap(),
            format!(
                concat!(
                    "{0} clean -v php56 php56-fpm\nPassword:\noutput: clean -v php56 php56-fpm\n",
                    "{0} install -v php56 {1}\noutput: install -v php56 {1}\n",
                    "{0} install -v php56-fpm {1}\noutput: install -v php56-fpm {1}\n",
                ),
                prefix, "configure.compiler=macports-clang-10"
            )
        );
    }
}
