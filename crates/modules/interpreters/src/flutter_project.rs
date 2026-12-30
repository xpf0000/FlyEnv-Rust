//! Project drawers share the Flutter command owner. After create succeeds,
//! report configuration failures separately so registration can still proceed.
use super::flutter_files::{self, Config, Settings};
#[cfg(target_os = "macos")]
use super::{InterpreterModule, ProjectRuntime};
use flyenv_platform::command::catalog_output;
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::{Mutex, MutexGuard},
    time::Duration,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Read {
    project_dir: PathBuf,
    check_outdated: bool,
    flutter_bin: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Apply {
    project_dir: PathBuf,
    revision: String,
    settings: Settings,
    check_outdated: bool,
    flutter_bin: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Create {
    parent_dir: PathBuf,
    template: Template,
    settings: Settings,
    check_outdated: bool,
    flutter_bin: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Template {
    App,
    Package,
    Plugin,
    Module,
    Skeleton,
}

#[derive(Serialize)]
struct Outdated {
    package: String,
    kind: String,
    current: String,
    upgradable: String,
    resolvable: String,
    latest: String,
}
#[derive(Serialize)]
pub(super) struct State {
    #[serde(flatten)]
    config: Config,
    outdated: Vec<Outdated>,
}
#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub(super) struct Report {
    project_path: PathBuf,
    output: String,
    logs: Vec<String>,
    warnings: Vec<String>,
    outdated: Vec<Outdated>,
}

fn parse_outdated(raw: &str) -> Result<Vec<Outdated>> {
    let data: Value = serde_json::from_str(raw).map_err(|e| Error::new("outdated", e))?;
    let items = data["packages"]
        .as_array()
        .ok_or_else(|| Error::new("outdated", "Missing package list"))?;
    Ok(items
        .iter()
        .map(|p| {
            let field = |v: &Value| v.as_str().unwrap_or_default().to_owned();
            let version = |key: &str| field(&p[key]["version"]);
            Outdated {
                package: field(&p["package"]),
                kind: field(&p["kind"]),
                current: version("current"),
                upgradable: version("upgradable"),
                resolvable: version("resolvable"),
                latest: version("latest"),
            }
        })
        .collect())
}

fn trim_output(text: &mut String) {
    if let Some((start, _)) = text.char_indices().rev().nth(119_999) {
        text.drain(..start);
    }
}

pub(super) struct Sdk<'a> {
    pub(super) command: Box<dyn Fn() -> Result<Command> + 'a>,
}
impl Sdk<'_> {
    fn run(&self, dir: &Path, args: &[&str], output: &mut String) -> Result<String> {
        let mut command = (self.command)()?;
        let out = catalog_output(
            command.current_dir(dir).args(args),
            Duration::from_secs(if args == ["pub", "outdated", "--json"] {
                20
            } else {
                3600
            }),
        )?;
        let stdout = String::from_utf8_lossy(&out.stdout);
        output.push_str(&stdout);
        output.push_str(&String::from_utf8_lossy(&out.stderr));
        trim_output(output);
        if !out.status.success() {
            return Err(Error::new(
                "flutter",
                format!("flutter {} ({})", args.join(" "), out.status),
            ));
        }
        Ok(stdout.into_owned())
    }
    fn outdated(&self, dir: &Path) -> Result<Vec<Outdated>> {
        parse_outdated(&self.run(dir, &["pub", "outdated", "--json"], &mut String::new())?)
    }
}

impl Report {
    fn configure(
        &mut self,
        revision: &str,
        settings: &Settings,
        template_count: usize,
        check: bool,
        sdk: Result<&Sdk<'_>>,
    ) -> Result<()> {
        let dir = &self.project_path;
        let applied = flutter_files::apply(dir, revision, settings)?;
        let pub_get = applied.requires_pub_get(&settings.dependencies[template_count..]);
        self.logs = applied.logs;
        self.warnings = applied.warnings;
        let sdk = match sdk {
            Ok(sdk) => sdk,
            Err(e) => {
                if check || pub_get {
                    self.warnings.push(e.message)
                }
                return Ok(());
            }
        };
        for (enabled, args) in [
            (pub_get, &["pub", "get"][..]),
            (
                applied.has_icon_config,
                &["pub", "run", "flutter_launcher_icons"][..],
            ),
        ] {
            if enabled {
                match sdk.run(dir, args, &mut self.output) {
                    Ok(_) => self
                        .logs
                        .push(format!("flutter {} completed", args.join(" "))),
                    Err(e) => self.warnings.push(e.message),
                }
            }
        }
        if check {
            match sdk.outdated(dir) {
                Ok(items) => {
                    self.outdated = items;
                    self.logs.push("pub outdated checked".into());
                }
                Err(e) => self.warnings.push(e.message),
            }
        }
        Ok(())
    }
}

#[cfg(target_os = "macos")]
impl ProjectCommands for InterpreterModule {
    fn projects(&self) -> &flyenv_core::language_projects::LanguageProjects {
        &self.projects
    }
    fn command_lock(&self) -> &Mutex<()> {
        &self.flutter_action
    }
    fn project_sdk(&self, choice: &str) -> Result<Sdk<'_>> {
        let bin = if choice.is_empty() {
            self.flutter_bin()?
        } else {
            let bin = PathBuf::from(choice);
            self.discover_binding(&bin)?;
            self.known(&bin)?;
            bin
        };
        let lease = self.flutter_lease(&bin)?;
        Ok(Sdk {
            command: Box::new(move || {
                let _keep_installation = &lease;
                let mut command = Command::new(&bin);
                self.android.configure(&mut command)?;
                Ok(command)
            }),
        })
    }
}

// Creation, configuration, partial results and outdated checks have one
// implementation. Each host owns SDK discovery, the installation lease and
// the environment of the verified command.
pub(super) trait ProjectCommands {
    fn projects(&self) -> &flyenv_core::language_projects::LanguageProjects;
    fn command_lock(&self) -> &Mutex<()>;
    fn project_sdk(&self, choice: &str) -> Result<Sdk<'_>>;

    fn project_dir(&self, path: &Path) -> Result<PathBuf> {
        if !path.is_absolute() || !path.is_dir() {
            return Err(Error::new("path", "Invalid Flutter project directory"));
        }
        let dir = path.canonicalize()?;
        if self
            .projects()
            .root()
            .parent()
            .is_some_and(|base| dir.starts_with(base))
        {
            return Err(Error::new("path", "Choose a project outside FlyEnv data"));
        }
        Ok(dir)
    }
    fn project_command(&self) -> Result<MutexGuard<'_, ()>> {
        self.command_lock()
            .try_lock()
            .map_err(|_| Error::new("busy", "A Flutter command is already running"))
    }
    fn read_flutter(&self, req: Read) -> Result<State> {
        let _active = self.project_command()?;
        let dir = self.project_dir(&req.project_dir)?;
        let config = flutter_files::read(&dir)?;
        let outdated = if req.check_outdated {
            self.project_sdk(&req.flutter_bin)
                .and_then(|sdk| sdk.outdated(&dir))
                .unwrap_or_default()
        } else {
            vec![]
        };
        Ok(State { config, outdated })
    }
    fn apply_flutter(&self, req: Apply) -> Result<Report> {
        let _active = self.project_command()?;
        let mut report = Report {
            project_path: self.project_dir(&req.project_dir)?,
            ..Default::default()
        };
        let sdk = self.project_sdk(&req.flutter_bin);
        if !req.flutter_bin.is_empty() {
            sdk.as_ref().map_err(Clone::clone)?;
        }
        report.configure(
            &req.revision,
            &req.settings,
            0,
            req.check_outdated,
            sdk.as_ref().map_err(Clone::clone),
        )?;
        Ok(report)
    }
    fn create_flutter(&self, req: Create) -> Result<Report> {
        let _active = self.project_command()?;
        let parent = self.project_dir(&req.parent_dir)?;
        let name = &req.settings.project_name;
        if !name.starts_with(|c: char| c.is_ascii_lowercase())
            || !name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        {
            return Err(Error::new("name", "Invalid Flutter project name"));
        }
        let dir = parent.join(name);
        match dir.symlink_metadata() {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
            Ok(_) => {
                return Err(Error::new(
                    "exists",
                    format!("Directory already exists: {}", dir.display()),
                ));
            }
        }
        let sdk = self.project_sdk(&req.flutter_bin)?;
        let mut args = vec![
            "create",
            match req.template {
                Template::App => "--template=app",
                Template::Package => "--template=package",
                Template::Plugin => "--template=plugin",
                Template::Module => "--template=module",
                Template::Skeleton => "--template=skeleton",
            },
        ];
        let org = req.settings.org_name.trim();
        if !org.is_empty() {
            args.extend(["--org", org]);
        }
        args.push(name);
        let mut output = String::new();
        if let Err(e) = sdk.run(&parent, &args, &mut output) {
            return Err(Error::new(e.code, format!("{}\n{output}", e.message)));
        }
        if !dir.is_dir() || dir.canonicalize()? != dir {
            return Err(Error::new(
                "path",
                "Flutter did not create the expected directory",
            ));
        }
        let mut report = Report {
            project_path: dir,
            output,
            ..Default::default()
        };
        if let Err(e) = flutter_files::read(&report.project_path).and_then(|state| {
            // A creation form contains only additions. Flutter templates can
            // themselves import packages such as plugin_platform_interface.
            let mut settings = req.settings;
            let mut template = state.dependencies;
            template.retain(|old| {
                !settings
                    .dependencies
                    .iter()
                    .any(|new| new.name.trim() == old.name)
            });
            let template_count = template.len();
            template.append(&mut settings.dependencies);
            settings.dependencies = template;
            report.configure(
                &state.revision,
                &settings,
                template_count,
                req.check_outdated,
                Ok(&sdk),
            )
        }) {
            report.warnings.push(e.message);
        }
        Ok(report)
    }
}

#[cfg(all(test, target_os = "macos"))]
use std::sync::Arc;
#[cfg(all(test, target_os = "macos"))]
mod tests;
