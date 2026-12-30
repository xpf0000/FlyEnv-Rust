mod catalog;
use super::{gvm_root, release, releases::archive_suffix, runtime_root};
use flyenv_core::files::{checked_private_file, import_config};
use flyenv_shared::{Error, Result, lock};
use flyenv_terminal::{CommandSpec, OpenMode, Opened, Program, SessionOptions, TerminalManager};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub struct Manager {
    terminals: Arc<TerminalManager>,
    mutation: Mutex<Option<u64>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Empty {}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    root: Option<PathBuf>,
    installed: Vec<String>,
    cached: Vec<String>,
    default_name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DefaultRequest {
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OpenRequest {
    name: String,
    action: Action,
    confirmed: bool,
    cols: u16,
    rows: u16,
    resume_only: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Action {
    Bootstrap,
    Install,
    Uninstall,
    Default,
}

impl Action {
    fn token(&self) -> &'static str {
        match self {
            Self::Bootstrap => "bootstrap",
            Self::Default => "default",
            Self::Install => "install",
            Self::Uninstall => "uninstall",
        }
    }
}

fn official_name(name: &str) -> bool {
    name.strip_prefix("go")
        .and_then(release)
        .is_some_and(|(parts, stage, _)| parts.len() == 3 && stage == 2)
}

fn check_name(name: &str) -> Result<()> {
    if !official_name(name) {
        return Err(Error::new("argument", "Select an official Go release"));
    }
    Ok(())
}

fn sort_names(names: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut names = names.into_iter().collect::<Vec<_>>();
    names.sort_by_cached_key(|name| std::cmp::Reverse(release(&name[2..])));
    names
}

struct Root(PathBuf);

impl Root {
    fn discover() -> Result<Option<Self>> {
        let Some(root) = gvm_root() else {
            return Ok(None);
        };
        let root = match root.canonicalize() {
            Ok(root) => root,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        let init = root.join("scripts/gvm");
        if !init.try_exists()? {
            return Ok(None);
        }
        checked_private_file(&init, &root)?;
        let root = Self(root);
        // A custom installation can provide a self-contained init script.
        // Check the stock script and saved default before sourcing either.
        for file in [
            root.path("scripts/gvm-default", false)?,
            root.default_path()?,
        ] {
            if file.try_exists()? {
                checked_private_file(&file, &root.0)?;
            }
        }
        Ok(Some(root))
    }

    fn open() -> Result<Self> {
        Self::discover()?.ok_or_else(|| Error::new("gvmMissing", "Go Version Manager is missing"))
    }

    fn path(&self, relative: impl AsRef<Path>, directory: bool) -> Result<PathBuf> {
        let path = self.0.join(relative);
        match path.symlink_metadata() {
            Ok(metadata)
                if metadata.file_type().is_symlink()
                    || !(if directory {
                        metadata.is_dir()
                    } else {
                        metadata.is_file()
                    })
                    || path.canonicalize()? != path =>
            {
                return Err(Error::new("ownership", "GVM path changed"));
            }
            Ok(_) => (),
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
        Ok(path)
    }

    fn installed(&self) -> Result<Vec<String>> {
        let gos = self.path("gos", true)?;
        let listing = match fs::read_dir(gos) {
            Ok(listing) => listing,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(vec![]),
            Err(e) => return Err(e.into()),
        };
        let mut names = Vec::new();
        for item in listing {
            let item = item?;
            let Ok(name) = item.file_name().into_string() else {
                continue;
            };
            if official_name(&name) && item.file_type()?.is_dir() {
                names.push(name);
            }
        }
        Ok(sort_names(names))
    }

    fn cached(&self) -> Result<Vec<String>> {
        let Some(suffix) = archive_suffix() else {
            return Ok(vec![]);
        };
        let directory = self.path("archive", true)?;
        let listing = match fs::read_dir(directory) {
            Ok(listing) => listing,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(vec![]),
            Err(e) => return Err(e.into()),
        };
        let mut names = Vec::new();
        for item in listing {
            let item = item?;
            let entry = item.file_name();
            if let Some(name) = entry.to_str().and_then(|s| s.strip_suffix(suffix))
                && official_name(name)
                && item.file_type()?.is_file()
                && checked_private_file(&item.path(), &self.0).is_ok()
            {
                names.push(name.to_owned());
            }
        }
        Ok(sort_names(names))
    }

    fn default_path(&self) -> Result<PathBuf> {
        self.path("environments", true)?;
        self.path("environments/default", false)
    }

    fn current_default(&self) -> Result<Option<String>> {
        let path = self.default_path()?;
        if !path.try_exists()? {
            return Ok(None);
        }
        let body = import_config(&checked_private_file(&path, &self.0)?)?;
        Ok(environment_name(&body).map(str::to_owned))
    }

    fn verify_action_files(&self, name: &str) -> Result<()> {
        for dir in [
            "gos",
            "environments",
            "archive",
            "archive/package",
            "logs",
            "pkgsets",
        ] {
            self.path(dir, true)?;
        }
        self.path(format!("gos/{name}"), true)?;
        self.path(format!("pkgsets/{name}"), true)?;
        self.path(format!("environments/{name}"), false)?;
        if let Some(suffix) = archive_suffix() {
            let archive = self.path(format!("archive/{name}{suffix}"), false)?;
            if archive.try_exists()? {
                checked_private_file(&archive, &self.0)?;
            }
        }
        let default = self.default_path()?;
        if default.try_exists()? {
            checked_private_file(&default, &self.0)?;
        }
        Ok(())
    }
}

fn environment_name(body: &str) -> Option<&str> {
    body.lines()
        .map(str::trim)
        .filter_map(|line| {
            let line = line.strip_prefix("export gvm_go_name; ").unwrap_or(line);
            line.strip_prefix("export ")
                .unwrap_or(line)
                .strip_prefix("gvm_go_name=")
        })
        .next_back()
        .map(|value| value.trim_matches(['"', '\'']))
        .filter(|value| official_name(value))
}

impl Manager {
    pub fn new(terminals: Arc<TerminalManager>) -> Self {
        Self {
            terminals,
            mutation: Default::default(),
        }
    }

    pub fn status(&self) -> Result<Status> {
        let Some(root) = Root::discover()? else {
            return Ok(Status {
                root: None,
                installed: vec![],
                cached: vec![],
                default_name: None,
            });
        };
        let installed = root.installed()?;
        let cached = root.cached()?;
        let default_name = root
            .current_default()?
            .filter(|name| installed.contains(name));
        Ok(Status {
            root: Some(root.0),
            installed,
            cached,
            default_name,
        })
    }

    pub fn releases(&self) -> Result<Vec<String>> {
        let suffix = archive_suffix()
            .ok_or_else(|| Error::new("platform", "Go has no binary archive for this platform"))?;
        let names: BTreeSet<_> = super::releases::official()?
            .into_iter()
            .filter(|release| {
                official_name(&release.version)
                    && release.files.iter().any(|file| {
                        file.filename.strip_suffix(suffix) == Some(release.version.as_str())
                    })
            })
            .map(|release| release.version)
            .collect();
        if names.is_empty() {
            return Err(Error::new(
                "gvmCatalog",
                "The official Go release list is empty",
            ));
        }
        Ok(sort_names(names))
    }

    fn idle(&self, current: Option<u64>) -> Result<()> {
        if let Some(id) = current
            && self
                .terminals
                .running(id)
                .map_err(|error| Error::new("terminal", error))?
                == Some(true)
        {
            return Err(Error::new("busy", "A GVM operation is already running"));
        }
        Ok(())
    }

    pub fn set_default(&self, req: DefaultRequest) -> Result<Status> {
        check_name(&req.name)?;
        let guard = lock(&self.mutation)?;
        self.idle(*guard)?;
        let root = Root::open()?;
        root.verify_action_files(&req.name)?;
        let bin = root.0.join(format!("gos/{}/bin/go", req.name));
        if bin.canonicalize()? != bin || !bin.is_file() {
            return Err(Error::new(
                "gvmMissing",
                "The selected go executable is missing",
            ));
        }
        runtime_root(&bin)?;
        let environment = root.0.join(format!("environments/{}", req.name));
        let text = import_config(&checked_private_file(&environment, &root.0)?)?;
        if environment_name(&text) != Some(&req.name) {
            return Err(Error::new(
                "gvmEnvironment",
                "The installed GVM environment changed",
            ));
        }
        // An actual gvm use --default copies this stock environment verbatim. Publish atomically.
        let path = root.default_path()?;
        let mut file = tempfile::NamedTempFile::new_in(root.0.join("environments"))?;
        file.write_all(text.as_bytes())?;
        file.as_file().sync_all()?;
        file.persist(path).map_err(|error| error.error)?;
        self.status()
    }

    pub fn open(&self, req: OpenRequest) -> Result<Opened> {
        if matches!(req.action, Action::Bootstrap) {
            if !req.name.is_empty() {
                return Err(Error::new("argument", "The installer takes no version"));
            }
        } else {
            check_name(&req.name)?;
        }
        let owner = "go-version-manager";
        let options = SessionOptions {
            namespace: Some("golang".into()),
            key: format!("gvm-{}-{}", req.action.token(), req.name),
            cols: req.cols,
            rows: req.rows,
            mode: if req.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
        };
        let err = |message| Error::new("terminal", message);
        let mut guard = lock(&self.mutation)?;
        if let Some(open) = self.terminals.existing(&options, owner).map_err(err)? {
            return Ok(open);
        }
        if req.resume_only {
            return Err(err("terminal.session_missing".into()));
        }
        if !req.confirmed {
            return Err(Error::new("confirmation", "Confirm the GVM version change"));
        }
        self.idle(*guard)?;
        let (cwd, args) = if matches!(req.action, Action::Bootstrap) {
            if Root::discover()?.is_some() {
                return Err(Error::new("superseded", "GVM is already installed"));
            }
            let home = std::env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_absolute() && path.is_dir())
                .ok_or_else(|| Error::new("path", "Missing home directory"))?;
            (home, vec![
                "--noprofile".into(), "--norc".into(), "-c".into(),
                "set -o pipefail; curl -q -fsSL https://raw.githubusercontent.com/moovweb/gvm/master/binscripts/gvm-installer | /bin/bash".into(),
                "flyenv-gvm-installer".into(),
            ])
        } else {
            let root = Root::open()?;
            root.verify_action_files(&req.name)?;
            let installing = matches!(req.action, Action::Install);
            if root.installed()?.contains(&req.name) == installing {
                return Err(Error::new(
                    "superseded",
                    "GVM installation state changed. Refresh the list.",
                ));
            }
            let path = root
                .0
                .to_str()
                .ok_or_else(|| Error::new("path", "Invalid GVM path"))?;
            let action = req.action.token().to_owned();
            let pattern = format!("^{}$", req.name.replace('.', r"\."));
            let args = vec![
                "--noprofile".into(),
                "--norc".into(),
                "-c".into(),
                include_str!("gvm-operation.sh").into(),
                "flyenv-gvm".into(),
                path.to_owned(),
                action,
                req.name,
                pattern,
            ];
            (root.0, args)
        };
        let opened = self
            .terminals
            .open(
                options,
                owner,
                CommandSpec {
                    program: Program::Executable {
                        path: "/bin/bash".into(),
                        args,
                    },
                    cwd: Some(cwd),
                    env: {
                        let mut env = flyenv_core::download::proxy_environment();
                        env.insert("BASH_ENV".into(), String::new());
                        env
                    },
                },
            )
            .map_err(err)?;
        *guard = Some(opened.id);
        Ok(opened)
    }
}
