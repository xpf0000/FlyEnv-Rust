//! A native folder selection grants project creation in that specific directory.
//! Only the trusted catalog can supply package names and constraints to Composer.
mod publish;
use super::*;
use flyenv_core::language_projects::ProjectRuntime;
use flyenv_shared::Error;
use flyenv_terminal::{CommandSpec, OpenMode, Opened, Program, SessionOptions, TerminalManager};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    os::unix::fs::{MetadataExt, symlink},
};

#[derive(Deserialize)]
struct Framework {
    package: String,
    list: Vec<Version>,
}
#[derive(Deserialize)]
struct Version {
    version: String,
}

fn package(name: &str, version: &str) -> Result<String> {
    let mut all: BTreeMap<String, Framework> =
        serde_json::from_str(include_str!("../../../../contracts/php-templates.json"))
            .map_err(|e| Error::new("catalog", e))?;
    all.remove(name)
        .filter(|f| f.list.iter().any(|v| v.version == version))
        .map(|f| f.package)
        .ok_or_else(|| Error::new("selection", "Select a framework version"))
}

#[derive(Clone)]
struct Folder {
    path: PathBuf,
    identity: (u64, u64),
}

impl Folder {
    fn read(path: &Path) -> Result<Self> {
        let path = path.canonicalize()?;
        let m = path.metadata()?;
        if !m.is_dir() || path.parent().is_none() {
            return Err(Error::new("directory", "Select a project directory"));
        }
        Ok(Self {
            path,
            identity: (m.dev(), m.ino()),
        })
    }
    fn check(&self) -> Result<()> {
        let current = Self::read(&self.path)?;
        if current.path != self.path || current.identity != self.identity {
            return Err(changed());
        }
        Ok(())
    }
}
fn changed() -> Error {
    Error::new("selection", "Select the project directory again")
}
fn terminal(message: String) -> Error {
    Error::new("terminal", message)
}

type VerifyComposer = dyn Fn(&Path) -> Result<()> + Send + Sync;
struct Publication {
    owner: String,
    // Keep the receipt after success so a lost bridge reply can be replayed.
    plan: Option<publish::Plan>,
}
pub(super) struct Creator {
    terminals: Arc<TerminalManager>,
    verify: Arc<VerifyComposer>,
    folder: Mutex<Option<Folder>>,
    pending: Arc<Mutex<Option<Publication>>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Request {
    dir: PathBuf,
    php: String,
    composer: String,
    framework: String,
    version: String,
    confirmed: bool,
    cols: u16,
    rows: u16,
    resume_only: bool,
}

impl PhpModule {
    pub fn with_creation(
        mut self,
        terminals: Arc<TerminalManager>,
        verify: impl Fn(&Path) -> Result<()> + Send + Sync + 'static,
    ) -> Self {
        self.creator = Some(Creator {
            terminals,
            verify: Arc::new(verify),
            folder: Mutex::default(),
            pending: Default::default(),
        });
        self
    }
    fn creator(&self) -> Result<&Creator> {
        self.creator
            .as_ref()
            .ok_or_else(|| Error::new("unavailable", "Project creation is unavailable"))
    }
    pub(super) fn select_destination(&self, path: &Path) -> Result<PathBuf> {
        let folder = Folder::read(path)?;
        if self
            .owner
            .path
            .parent()
            .is_some_and(|data| folder.path.starts_with(data))
        {
            return Err(Error::new(
                "directory",
                "Choose a directory outside application data",
            ));
        }
        let selected = folder.path.clone();
        *lock(&self.creator()?.folder)? = Some(folder);
        Ok(selected)
    }

    // Only the last successful Composer run can leave a resumable merge.
    // Reuse the captured directory descriptors, never adopt an existing tree.
    pub(super) fn retry_publication(&self, req: Request) -> Result<bool> {
        if !req.confirmed || req.resume_only {
            return Err(changed());
        }
        let creator = self.creator()?;
        let folder = lock(&creator.folder)?;
        let chosen = folder
            .as_ref()
            .filter(|f| f.path == req.dir)
            .ok_or_else(changed)?;
        chosen.check()?;
        let mut pending = lock(&creator.pending)?;
        let Some(receipt) = pending.as_mut() else {
            return Ok(false);
        };
        if receipt.owner != req.owner() {
            return Err(changed());
        }
        if let Some(plan) = &receipt.plan {
            plan.finish()?;
            receipt.plan = None;
        }
        Ok(true)
    }

    pub(super) fn create_project(&self, req: Request) -> Result<Opened> {
        let creator = self.creator()?;
        if !req.confirmed || req.cols == 0 || req.rows == 0 {
            return Err(Error::new("argument", "Confirm project creation"));
        }
        let package = package(&req.framework, &req.version)?;
        let options = SessionOptions {
            namespace: Some("php".into()),
            key: "create-project".into(),
            cols: req.cols,
            rows: req.rows,
            mode: if req.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
        };
        let owner = req.owner();
        if let Some(open) = creator
            .terminals
            .existing(&options, &owner)
            .map_err(terminal)?
        {
            return Ok(open);
        }
        if req.resume_only {
            return Err(Error::new("missing", "Project terminal closed"));
        }
        let folder = lock(&creator.folder)?
            .clone()
            .filter(|f| f.path == req.dir)
            .ok_or_else(changed)?;
        folder.check()?;
        // PATH may itself point to a signed installation or a symlink to it.
        // Keep the original request identity for resume and publication retries.
        let mut req = req;
        if req.composer.is_empty()
            && let Some(path) = req.managed_composer()
        {
            req.composer = path.to_str().ok_or_else(changed)?.to_owned();
        }
        let verify = || -> Result<()> {
            if !req.php.is_empty() {
                self.known(Path::new(&req.php))?;
            }
            if !req.composer.is_empty() {
                (creator.verify)(Path::new(&req.composer))?;
            }
            Ok(())
        };
        verify()?;
        let wordpress = req.framework == "WordPress";
        let (command, workspace) = req.command(&package)?;
        let reservation = creator
            .terminals
            .reserve_interactive(options, &owner, command)
            .map_err(terminal)?;
        let destination = folder.clone();
        let framework = req.framework.to_ascii_lowercase();
        let pending = Arc::clone(&creator.pending);
        let task = reservation.after_success(Box::new(move || {
            let _workspace = workspace;
            let publish = || -> Result<()> {
                destination.check()?;
                if wordpress {
                    return Ok(());
                }
                let plan = publish::Plan::capture(&destination, &framework)?;
                if let Err(error) = plan.finish() {
                    *lock(&pending)? = Some(Publication {
                        owner: owner.clone(),
                        plan: Some(plan),
                    });
                    return Err(error);
                }
                Ok(())
            };
            publish().map_err(|e| e.to_string())
        }));
        let prepare = || -> Result<()> {
            verify()?;
            folder.check()?;
            if wordpress {
                publish::write_wordpress(&folder, &req.version)?;
            } else {
                // Composer must never reuse an unrelated checkout or follow a dangling link.
                let staging = folder.path.join("flyenv-create-project");
                match staging.symlink_metadata() {
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                    Err(e) => return Err(e.into()),
                    Ok(_) => {
                        return Err(Error::new(
                            "conflict",
                            format!("Already exists: {}", staging.display()),
                        ));
                    }
                }
            }
            Ok(())
        };
        // A different accepted command supersedes the previous retry.
        let mut prior = lock(&creator.pending)?;
        let result = task
            .launch(|| prepare().map_err(|e| e.to_string()))
            .map_err(terminal);
        if result.is_ok() {
            *prior = None
        }
        result
    }
}

impl Request {
    fn owner(&self) -> String {
        let mut hash = Sha256::new();
        for field in [
            self.dir.as_os_str().as_encoded_bytes(),
            self.php.as_bytes(),
            self.composer.as_bytes(),
            self.framework.as_bytes(),
            self.version.as_bytes(),
        ] {
            hash.update(field);
            hash.update([0]);
        }
        format!("php-create:{:x}", hash.finalize())
    }

    fn managed_composer(&self) -> Option<PathBuf> {
        let path = env::var_os("PATH").unwrap_or_default();
        let candidate = Path::new(&self.php)
            .parent()
            .map(Path::to_owned)
            .into_iter()
            .chain(env::split_paths(&path))
            .map(|dir| self.dir.join(dir).join("composer"))
            .find(|file| {
                file.metadata()
                    .is_ok_and(|m| m.is_file() && m.mode() & 0o111 != 0)
            })?
            .canonicalize()
            .ok()?;
        let receipt = candidate
            .parent()?
            .join(flyenv_core::download::managed_zip::RECEIPT);
        receipt.is_file().then_some(candidate)
    }

    fn command(&self, package: &str) -> Result<(CommandSpec, tempfile::TempDir)> {
        // Positional arguments preserve spaces and literal shell characters. The
        // same PHP/Composer pair must run both stages, including plugin scripts.
        let wordpress = self.framework == "WordPress";
        let script = if wordpress {
            r#""$@" self-update && exec "$@" update"#
        } else {
            r#"pkg=$1; ver=$2; shift 2; "$@" self-update && exec "$@" create-project --prefer-dist "$pkg" flyenv-create-project "$ver""#
        };
        let mut args = vec!["-c".to_owned(), script.to_owned(), "php-create".to_owned()];
        if !wordpress {
            args.extend([package.to_owned(), self.version.clone()]);
        }
        let mut vars = BTreeMap::new();
        let workspace = tempfile::Builder::new()
            .prefix("flyenv-php-create-")
            .tempdir()?;
        if !self.php.is_empty() {
            let cli = Path::new(&self.php);
            let mut paths = vec![];
            if cli.file_name().is_none_or(|name| name != "php") {
                symlink(cli, workspace.path().join("php"))?;
                paths.push(workspace.path().to_owned());
            }
            paths.push(cli.parent().ok_or_else(changed)?.to_owned());
            if let Some(path) = env::var_os("PATH") {
                paths.extend(env::split_paths(&path));
            }
            let path = env::join_paths(paths).map_err(|e| Error::new("path", e))?;
            vars.insert(
                "PATH".into(),
                path.into_string()
                    .map_err(|_| Error::new("path", "Invalid PATH"))?,
            );
        }
        if self.composer.is_empty() {
            args.push("composer".to_owned());
        } else {
            args.push(if self.php.is_empty() {
                "php".to_owned()
            } else {
                self.php.clone()
            });
            // self-update must not replace the signed installed PHAR or
            // invalidate its discovery identity. Run both stages on a copy.
            let copy = workspace.path().join("composer.phar");
            fs::copy(&self.composer, &copy)?;
            args.push(copy.to_str().ok_or_else(changed)?.to_owned());
        }
        Ok((
            CommandSpec {
                program: Program::Executable {
                    path: "/bin/sh".into(),
                    args,
                },
                cwd: Some(self.dir.clone()),
                env: vars,
            },
            workspace,
        ))
    }
}
