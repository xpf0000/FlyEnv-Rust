//! A project owns its registration. The application owns the single shared
//! PowerShell install. No file, project or execution lock crosses a prompt.
use super::{
    LanguageProject, LanguageProjects, ProjectList, ProjectRuntime, environment, files, lock,
    project_id, shell,
};
use flyenv_shared::{Error, Result};
use std::{
    path::Path,
    sync::{Arc, Mutex},
};

pub type StartShell = Arc<dyn Fn() -> Result<ShellStep> + Send + Sync>;
pub type ResumeShell = Arc<dyn Fn() -> Result<Vec<String>> + Send + Sync>;

#[derive(Clone)]
pub enum ShellStep {
    Ready(Vec<String>),
    Choice { prompt: Error, resume: ResumeShell },
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Resolution {
    ticket: String,
    #[serde(default)]
    cancel: bool,
}

#[derive(Default)]
pub(super) struct Windows {
    pub(super) start: Option<StartShell>,
    pending: Mutex<Option<Waiting>>,
}

struct Waiting {
    ticket: String,
    intent: Registration,
    resume: ResumeShell,
}

struct Registration {
    snapshot: ProjectList,
    id: String,
    // Ordinary additions wait for setup. Edits and SDK-created projects are durable.
    document: Option<String>,
    environment: String,
}

impl Registration {
    fn item(&self) -> Result<&LanguageProject> {
        self.snapshot
            .items
            .iter()
            .find(|p| p.id == self.id)
            .ok_or_else(|| Error::new("projects", "Missing project"))
    }
    fn rolled_back(
        mut self,
        error: Error,
        rollback: Result<Option<String>>,
        warning: Option<String>,
    ) -> Result<ProjectList> {
        self.snapshot.directory_warning = rollback.as_ref().ok().cloned().flatten().or(warning);
        self.failed(shell::with_rollback(error, rollback.map(drop)))
    }
    fn failed(mut self, mut error: Error) -> Result<ProjectList> {
        if self.document.is_some() {
            if let Some(detail) = self
                .snapshot
                .directory_warning
                .as_ref()
                .filter(|s| !s.is_empty())
            {
                if error.code == "windows_choice_cancelled" {
                    return Err(Error::new(
                        "windows_shell_directory_warning",
                        detail.as_str(),
                    ));
                }
                error.message.push('\n');
                error.message.push_str(detail);
            }
            return Err(error);
        }
        if error.code != "windows_choice_cancelled" {
            self.snapshot.environment_error = Some(error.to_string());
        }
        Ok(self.snapshot)
    }
}

fn environment_revision(path: &Path) -> Result<String> {
    let file = path.join(".flyenv");
    files::checked_private_file(&file, path)?;
    #[cfg(windows)]
    flyenv_platform::windows_private::open(&file, false)?;
    Ok(files::read_config(&file, path)?.revision)
}

fn conflict() -> Error {
    Error::new(
        "conflict",
        "Project or environment changed. Reload before saving",
    )
}

impl LanguageProjects {
    /// Windows version discovery uses the parent of the managed project directory.
    #[cfg(windows)]
    pub fn installation_root(&self) -> Result<&Path> {
        self.root()
            .parent()
            .ok_or_else(|| Error::new("projects", "Invalid module directory"))
    }

    /// Exposed only by the SDK creation flow. A regular save has no parameter
    /// capable of opting into this registration order.
    pub fn created_registration<'a>(
        &'a self,
        runtime: &'a dyn ProjectRuntime,
    ) -> super::ModuleOperation<'a> {
        super::ModuleOperation::new("registerCreatedProject", move |request: super::Save| {
            if request.shell_resolution.is_none()
                && (!request.project.id.is_empty() || request.project.is_service)
            {
                return Err(Error::new(
                    "projects",
                    "Expected a newly created non-service project",
                ));
            }
            self.save_entry(runtime, request, super::Edit::Created)
        })
    }

    pub fn set_windows_shell(&mut self, start: Option<StartShell>) {
        self.windows.start = start;
    }

    fn check_registration(&self, registration: &Registration) -> Result<()> {
        let path = self.project_file()?;
        if self.project_snapshot(&path)?.revision != registration.snapshot.revision {
            return Err(conflict());
        }
        Ok(())
    }

    pub(super) fn prepare_windows(
        &self,
        runtime: &dyn ProjectRuntime,
        snapshot: ProjectList,
        id: String,
        document: Option<String>,
        config: Option<&str>,
        full_edit: bool,
    ) -> Result<ProjectList> {
        let mut intent = Registration {
            snapshot,
            id,
            document,
            environment: String::new(),
        };
        let prepare = || -> Result<String> {
            let _guard = lock(&self.project_lock)?;
            self.check_registration(&intent)?;
            let item = intent.item()?;
            if intent.document.is_some() {
                // Catch a read-only registry before touching any user file.
                std::fs::File::options()
                    .write(true)
                    .open(self.project_file()?)?;
                runtime.save_project_config(item, full_edit, config)?;
            }
            self.write_environment(runtime, item)?;
            environment_revision(&item.path)
        };
        intent.environment = match prepare() {
            Ok(revision) => revision,
            Err(error) => return intent.failed(error),
        };
        self.install_for_project(runtime, intent, None)
    }

    pub(super) fn resolve_windows(
        &self,
        runtime: &dyn ProjectRuntime,
        resolution: Resolution,
    ) -> Result<ProjectList> {
        let waiting = {
            let mut slot = lock(&self.windows.pending)?;
            if slot
                .as_ref()
                .is_none_or(|wait| wait.ticket != resolution.ticket)
            {
                return Err(Error::new("expired", "This project shell request expired"));
            }
            slot.take().ok_or_else(conflict)?
        };
        if resolution.cancel {
            return waiting
                .intent
                .failed(Error::new("windows_choice_cancelled", "Cancelled"));
        }
        self.install_for_project(runtime, waiting.intent, Some(waiting.resume))
    }

    fn install_for_project(
        &self,
        runtime: &dyn ProjectRuntime,
        mut intent: Registration,
        resume: Option<ResumeShell>,
    ) -> Result<ProjectList> {
        let item = intent.item()?;
        let directory = item.path.clone();
        let owner = self.shell_key(&intent.id)?;
        let validate = || -> Result<()> {
            self.check_registration(&intent)?;
            if directory.canonicalize()? != directory
                || environment_revision(&directory)? != intent.environment
            {
                return Err(conflict());
            }
            Ok(())
        };
        let stage = || {
            if resume.is_some() {
                if !item.bin_bin.is_empty() {
                    let (version, path) = runtime.known(Path::new(&item.bin_bin))?;
                    if !runtime.same_version(&item.bin_version, &version)
                        || path != Path::new(&item.bin_path)
                    {
                        return Err(conflict());
                    }
                }
                if intent.document.is_some()
                    && intent.snapshot.items.len() > 3
                    && !(self.active_license)()?
                {
                    return Err(Error::new(
                        "license",
                        "A license is required for more than three projects",
                    ));
                }
            }
            let _guard = lock(&self.project_lock)?;
            let _environment = lock(&environment::EDIT)?;
            validate()?;
            let grant = self
                .update_shell(&intent.id, Some(&directory), true)?
                .ok_or_else(conflict)?;
            Ok((grant.added(&owner, &directory), grant.warning))
        };
        let (added, warning) = match stage() {
            Ok(data) => data,
            Err(error) => return intent.failed(error),
        };
        let rollback = || {
            if added {
                self.revoke_provisional(&owner, &directory)
            } else {
                Ok(None)
            }
        };
        let installation = match (resume, self.windows.start.as_ref()) {
            (Some(finish), _) => finish().map(ShellStep::Ready),
            (None, Some(start)) => start(),
            (None, None) => Ok(ShellStep::Ready(vec![])),
        };
        let warnings = match installation {
            Ok(ShellStep::Choice { prompt, resume }) => {
                intent.snapshot.directory_warning = rollback()?.or(warning);
                let mut request: serde_json::Value =
                    serde_json::from_str(&prompt.message).map_err(|_| conflict())?;
                let ticket = project_id()?;
                request["ticket"] = ticket.clone().into();
                *lock(&self.windows.pending)? = Some(Waiting {
                    ticket,
                    intent,
                    resume,
                });
                return Err(Error::new(prompt.code, request));
            }
            Ok(ShellStep::Ready(warnings)) => warnings,
            Err(error) => return intent.rolled_back(error, rollback(), warning),
        };
        let publish = || -> Result<String> {
            let _guard = lock(&self.project_lock)?;
            let _environment = lock(&environment::EDIT)?;
            validate()?;
            if let Some(text) = &intent.document {
                let saved = files::save_private_config(
                    &self.project_file()?,
                    self.root(),
                    text,
                    &intent.snapshot.revision,
                )?;
                Ok(saved.revision)
            } else {
                Ok(intent.snapshot.revision.clone())
            }
        };
        match publish() {
            Ok(revision) => intent.snapshot.revision = revision,
            Err(error) => return intent.rolled_back(error, rollback(), warning),
        }
        intent.snapshot.directory_warning = warning;
        if !warnings.is_empty() {
            intent.snapshot.shell_warning = Some(warnings.join("\n"));
        }
        Ok(intent.snapshot)
    }
}
