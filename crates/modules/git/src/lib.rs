//! The macOS Git environment page, its fixed diagnostics and install actions.
#![cfg(target_os = "macos")]

mod diagnostics;

use diagnostics::LoginEnvironment;
use flyenv_core::package_manager::{
    catalog,
    homebrew::{Confirmation, Formula, HomebrewCoordinator, PackageAction, PackageRequest},
};
use flyenv_module_api::{
    module::{ModuleManifest, ModuleOperation, SoftwareModule},
    package_catalog::{PackageManagers, PackageSource},
};
use flyenv_platform::{command::check_active, discovery_env::DiscoveryEnvironment};
use flyenv_shared::{Error, Result, lock};
use flyenv_terminal::{CommandSpec, OpenMode, Opened, Program, SessionOptions, TerminalManager};
use serde::{Deserialize, Serialize};
use std::{
    io,
    path::{Path, PathBuf},
    process::Output,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "git",
    capabilities: &["terminal"],
};

pub struct GitModule {
    discovery: Arc<DiscoveryEnvironment>,
    terminals: Arc<TerminalManager>,
    packages: Arc<HomebrewCoordinator>,
    generation: AtomicU64,
    selected: Mutex<Option<(u64, Arc<LoginEnvironment>)>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Detection {
    generation: String,
    installed: bool,
    version: String,
    managers: PackageManagers,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Check {
    generation: String,
}

#[derive(Serialize)]
struct Row {
    label: &'static str,
    ok: bool,
    value: &'static str,
    message: String,
}

impl Row {
    fn from_output(label: &'static str, value: &'static str, result: io::Result<Output>) -> Self {
        let (ok, message) = match result {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);
                let ok = output.status.success();
                let text = if ok && !stdout.trim().is_empty() || stderr.trim().is_empty() {
                    stdout.trim()
                } else {
                    stderr.trim()
                };
                let message = if !ok && text.is_empty() {
                    format!("Check failed ({})", output.status)
                } else {
                    text.to_owned()
                };
                (ok, message)
            }
            Err(error) => (false, error.to_string()),
        };
        Self {
            label,
            ok,
            value,
            message,
        }
    }
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Source {
    Official,
    Brew,
    Port,
}

impl Source {
    fn name(self) -> &'static str {
        match self {
            Self::Official => "official",
            Self::Brew => "brew",
            Self::Port => "port",
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Install {
    source: Source,
    #[serde(default)]
    confirmed: bool,
    #[serde(default)]
    resume_only: bool,
    cols: u16,
    rows: u16,
}

impl GitModule {
    pub fn new(
        discovery: Arc<DiscoveryEnvironment>,
        terminals: Arc<TerminalManager>,
        packages: Arc<HomebrewCoordinator>,
    ) -> Self {
        Self {
            discovery,
            terminals,
            packages,
            generation: AtomicU64::new(0),
            selected: Mutex::default(),
        }
    }

    fn detect(&self) -> Result<Detection> {
        let generation = self.generation.fetch_add(1, Ordering::AcqRel) + 1;
        let login = Arc::new(LoginEnvironment::read()?);
        let version = Row::from_output("Git Version", "git --version", login.git_version());
        let managers = catalog::managers(&self.discovery)?;
        check_active()?;
        let mut selected = lock(&self.selected)?;
        if self.generation.load(Ordering::Acquire) != generation {
            return Err(superseded());
        }
        *selected = Some((generation, login));
        Ok(Detection {
            generation: generation.to_string(),
            installed: version.ok,
            version: version.message,
            managers,
        })
    }

    fn check(&self, request: Check) -> Result<Vec<Row>> {
        let serial = request
            .generation
            .parse::<u64>()
            .map_err(|_| superseded())?;
        let login = {
            let selected = lock(&self.selected)?;
            selected
                .as_ref()
                .filter(|(generation, _)| *generation == serial)
                .map(|(_, login)| Arc::clone(login))
                .ok_or_else(superseded)?
        };
        let probe = |name, args| {
            let bin = login.executable(name).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("{name}: command not found"),
                )
            })?;
            login.run(&bin, args)
        };
        let rows = vec![
            Row::from_output("Git Version", "git --version", login.git_version()),
            Row::from_output(
                "Git Path",
                "which git",
                login.run(Path::new("/usr/bin/which"), &["git"]),
            ),
            Row::from_output("SSH", "ssh -V", probe("ssh", &["-V"][..])),
            Row::from_output(
                "Git LFS",
                "git-lfs --version",
                probe("git-lfs", &["--version"][..]),
            ),
        ];
        check_active()?;
        if self.generation.load(Ordering::Acquire) != serial {
            return Err(superseded());
        }
        Ok(rows)
    }

    fn install(&self, request: Install) -> Result<Opened> {
        let options = SessionOptions {
            namespace: Some("git".into()),
            key: "git-install".into(),
            cols: request.cols,
            rows: request.rows,
            mode: if request.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
        };
        let confirmation = if request.confirmed {
            Confirmation::Confirmed
        } else {
            Confirmation::Required
        };
        if let Source::Brew = request.source {
            return self.packages.open(
                &self.terminals,
                options,
                PackageRequest {
                    formula: Formula::new("git")
                        .map_err(|message| Error::new("argument", message))?,
                    action: PackageAction::Install,
                    confirmation,
                },
                None,
            );
        }
        let owner = format!("git-install:{}", request.source.name());
        self.packages.open_prerequisite_with_brew(
            &self.terminals,
            options,
            &owner,
            confirmation,
            || {
                if let Source::Port = request.source {
                    let bin = catalog::locate(PackageSource::Port, false)?.ok_or_else(|| {
                        Error::new("managerMissing", "MacPorts executable not found")
                    })?;
                    return Ok((port_install(bin)?, None));
                }
                let brew = catalog::locate(PackageSource::Brew, false)?;
                let command = official(brew.as_deref())?;
                Ok((command, brew))
            },
        )
    }
}

fn superseded() -> Error {
    Error::new("superseded", "Run the Git environment check again")
}

fn port_install(bin: PathBuf) -> Result<CommandSpec> {
    let mut args = vec!["install".into(), "git".into()];
    let path = if bin == Path::new("/opt/local/bin/port") {
        args.insert(0, "/opt/local/bin/port".into());
        PathBuf::from("/usr/bin/sudo")
    } else {
        bin
    };
    check_active()?;
    Ok(CommandSpec {
        program: Program::Executable { path, args },
        ..Default::default()
    })
}

fn official(brew: Option<&Path>) -> Result<CommandSpec> {
    let brew = brew.unwrap_or_else(|| Path::new(""));
    let selected = brew
        .to_str()
        .ok_or_else(|| Error::new("path", "Invalid Homebrew executable path"))?;
    Ok(CommandSpec {
        program: Program::Executable {
            path: "/bin/sh".into(),
            args: vec![
                "-c".into(),
                r#"if [ -n "$1" ] && "$1" install git; then exit 0; fi
exec /usr/bin/xcode-select --install"#
                    .into(),
                "flyenv-git-official".into(),
                selected.into(),
            ],
        },
        ..Default::default()
    })
}

impl SoftwareModule for GitModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }

    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("checkInstalled", |_: Empty| self.detect()),
            ModuleOperation::new("check", |request: Check| self.check(request)),
            ModuleOperation::new("openTerminal", |request: Install| self.install(request)),
        ]
    }
}
