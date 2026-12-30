//! macOS language templates. Only compiled-in steps reach the PTY.
//! Folder grants and success receipts belong to one language, independent of views.
use super::{ModuleOperation, actions};
use flyenv_shared::{Error, Result, lock};
use flyenv_terminal::{CommandSpec, OpenMode, Opened, Program, SessionOptions, TerminalManager};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    env, fs,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex},
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Request {
    dir: PathBuf,
    framework: String,
    version: String,
    bin: String,
    confirmed: bool,
    cols: u32,
    rows: u32,
    resume_only: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reveal {
    dir: PathBuf,
}

#[derive(Deserialize)]
struct Recipe {
    steps: Vec<Step>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Step {
    Run(String),
    Write { file: String, contents: String },
}

fn changed() -> Error {
    Error::new("selection", "Select the project directory again")
}

fn terminal(message: String) -> Error {
    Error::new("terminal", message)
}

struct Folder {
    path: PathBuf,
    directory: fs::File,
}

impl Folder {
    fn verify(&self, path: &Path) -> Result<()> {
        if path != self.path || path.canonicalize()? != path {
            return Err(changed());
        }
        let current = path.metadata()?;
        let picked = self.directory.metadata()?;
        if current.dev() != picked.dev() || current.ino() != picked.ino() {
            return Err(changed());
        }
        Ok(())
    }
}

#[derive(Default)]
struct Selection {
    folder: Option<Arc<Folder>>,
    created: bool,
}
impl Selection {
    fn checked(&self, dir: &Path) -> Result<Arc<Folder>> {
        let folder = self.folder.as_ref().ok_or_else(changed)?;
        folder.verify(dir)?;
        Ok(Arc::clone(folder))
    }
}

type Environment = BTreeMap<String, String>;

pub type VerifySelection = Arc<dyn Fn(&str, &Path) -> Result<()> + Send + Sync>;

pub struct Scaffolder {
    pub verifier: Option<VerifySelection>,
    module: &'static str,
    catalog: &'static str,
    terminals: Arc<TerminalManager>,
    selection: Arc<Mutex<Selection>>,
    configure: fn(&Path, &mut Environment) -> Result<()>,
}

impl Scaffolder {
    pub fn new(
        module: &'static str,
        catalog: &'static str,
        terminals: Arc<TerminalManager>,
    ) -> Self {
        Self {
            verifier: None,
            module,
            catalog,
            terminals,
            selection: Default::default(),
            configure: |_, _| Ok(()),
        }
    }

    pub fn with_environment(
        mut self,
        configure: fn(&Path, &mut Environment) -> Result<()>,
    ) -> Self {
        self.configure = configure;
        self
    }

    pub fn pick(&self, module_root: &Path, path: &Path) -> Result<PathBuf> {
        let path = path.canonicalize()?;
        if !path.is_dir()
            || path.parent().is_none()
            || module_root
                .parent()
                .is_some_and(|root| path.starts_with(root))
        {
            return Err(changed());
        }
        let folder = Arc::new(Folder {
            directory: fs::File::open(&path)?,
            path: path.clone(),
        });
        *lock(&self.selection)? = Selection {
            folder: Some(folder),
            created: false,
        };
        Ok(path)
    }

    pub fn operations(&self) -> [ModuleOperation<'_>; 2] {
        self.operations_with_launch(|_, launch| launch())
    }

    /// A runtime provider may serialize PTY admission with removal and retain
    /// the session id until the selected binary is no longer in use.
    pub fn operations_with_launch<'a>(
        &'a self,
        admit: impl Fn(&Path, &dyn Fn() -> Result<Opened>) -> Result<Opened> + 'a,
    ) -> [ModuleOperation<'a>; 2] {
        [
            ModuleOperation::new("createProject", move |request: Request| {
                admit(Path::new(&request.bin), &|| self.start(&request))
            }),
            ModuleOperation::new("openCreatedProject", |request: Reveal| {
                actions::launch(self.finder(&request.dir)?)?;
                Ok(true)
            }),
        ]
    }

    fn finder(&self, dir: &Path) -> Result<Command> {
        let selection = lock(&self.selection)?;
        if !selection.created {
            return Err(changed());
        }
        let folder = selection.checked(dir)?;
        let mut command = Command::new("/usr/bin/open");
        command.args(["-b", "com.apple.finder"]).arg(&folder.path);
        Ok(command)
    }

    fn start(&self, req: &Request) -> Result<Opened> {
        if !req.confirmed || req.version != "*" || req.rows == 0 || req.cols == 0 {
            return Err(Error::new("argument", "Confirm project creation"));
        }
        let mut catalog: BTreeMap<String, Recipe> =
            serde_json::from_str(self.catalog).map_err(|e| Error::new("catalog", e))?;
        let recipe = catalog
            .remove(&req.framework)
            .ok_or_else(|| Error::new("selection", "Select a project template"))?;
        let options = SessionOptions {
            namespace: Some(self.module.into()),
            key: "create-project".into(),
            cols: req
                .cols
                .try_into()
                .map_err(|_| Error::new("argument", "Invalid terminal width"))?,
            rows: req
                .rows
                .try_into()
                .map_err(|_| Error::new("argument", "Invalid terminal height"))?,
            mode: if req.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
        };
        let owner = req.owner();
        if let Some(opened) = self
            .terminals
            .existing(&options, &owner)
            .map_err(terminal)?
        {
            return Ok(opened);
        }
        if req.resume_only {
            return Err(Error::new("missing", "Project terminal closed"));
        }
        let folder = lock(&self.selection)?.checked(&req.dir)?;
        let command = self.command(req, recipe)?;
        let reservation = self
            .terminals
            .reserve_managed(options, &owner, command)
            .map_err(terminal)?;
        let selection = Arc::clone(&self.selection);
        let target = Arc::clone(&folder);
        reservation
            .after_success(Box::new(move || {
                let mut state = lock(&selection).map_err(|e| e.message)?;
                let current = state.checked(&target.path).map_err(|e| e.message)?;
                if !Arc::ptr_eq(&current, &target) {
                    return Err(changed().message);
                }
                state.created = true;
                Ok(())
            }))
            .launch(|| {
                if !req.bin.is_empty() {
                    let check = self
                        .verifier
                        .as_ref()
                        .ok_or("Runtime verification unavailable")?;
                    check(self.module, Path::new(&req.bin)).map_err(|e| e.message)?;
                }
                let mut state = lock(&self.selection).map_err(|e| e.message)?;
                let current = state.checked(&req.dir).map_err(|e| e.message)?;
                if !Arc::ptr_eq(&current, &folder) {
                    return Err(changed().message);
                }
                state.created = false;
                Ok(())
            })
            .map_err(terminal)
    }

    fn command(&self, req: &Request, recipe: Recipe) -> Result<CommandSpec> {
        let mut vars = Environment::new();
        #[cfg(target_os = "macos")]
        vars.extend(crate::download::proxy_environment());
        for key in ["BASH_ENV", "ENV", "CDPATH"] {
            vars.insert(key.into(), String::new());
        }
        if !req.bin.is_empty() {
            let bin = Path::new(&req.bin);
            let directory = bin
                .parent()
                .filter(|p| p.is_absolute())
                .ok_or_else(changed)?;
            let mut paths = vec![directory.to_owned()];
            if let Some(path) = env::var_os("PATH") {
                paths.extend(env::split_paths(&path));
            }
            let path = env::join_paths(paths).map_err(|e| Error::new("path", e))?;
            vars.insert("PATH".into(), path.into_string().map_err(|_| changed())?);
            (self.configure)(directory, &mut vars)?;
        }
        let mut script = String::new();
        let mut args = Vec::new();
        for step in recipe.steps {
            match step {
                Step::Run(line) => script.push_str(&line),
                Step::Write { file, contents } => {
                    let path = req.dir.join(&file);
                    if path.symlink_metadata().is_ok() {
                        return Err(Error::new(
                            "conflict",
                            format!("Already exists: {}", path.display()),
                        ));
                    }
                    // Source text is data. A second check and noclobber guard
                    // the creation after potentially long-running tool steps.
                    script.push_str(
                        r#"[[ ! -e "$1" && ! -L "$1" ]] || exit 1
printf '%s' "$2" > "$1"
shift 2"#,
                    );
                    args.extend([file, contents]);
                }
            }
            script.push('\n');
        }
        let mut argv = vec![
            "-eC".into(),
            "-o".into(),
            "pipefail".into(),
            "-c".into(),
            script,
            "create-project".into(),
        ];
        argv.extend(args);
        Ok(CommandSpec {
            program: Program::Executable {
                path: "/bin/bash".into(),
                args: argv,
            },
            cwd: Some(req.dir.clone()),
            env: vars,
        })
    }
}

impl Request {
    fn owner(&self) -> String {
        let mut hash = Sha256::new();
        for field in [
            self.dir.as_os_str().as_encoded_bytes(),
            self.bin.as_bytes(),
            self.framework.as_bytes(),
            self.version.as_bytes(),
        ] {
            hash.update(field);
            hash.update([0]);
        }
        format!("create-project:{:x}", hash.finalize())
    }
}
