//! Revision-checked project registration. Project files and child processes have separate owners.
mod actions;
#[cfg(target_os = "macos")]
mod scaffold;
pub use actions::ProjectEditor;
#[cfg(target_os = "macos")]
pub use scaffold::{Scaffolder, VerifySelection};
mod documents;
mod environment;
mod stored_runtime;
#[cfg(any(windows, test))]
mod windows;
#[cfg(windows)]
pub use shell::bash::install_git_bash;
#[cfg(windows)]
pub use windows::{ShellStep, StartShell};
pub(crate) mod shell;
use documents::PickedBinding;
mod run;
#[cfg(test)]
mod stored_ports_tests;
use crate::files;
use flyenv_module_api::module::ModuleOperation;
use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeSet,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct ProjectFile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    selection: Option<String>,
    name: String,
    path: String,
}

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum CommandType {
    Command,
    File,
}

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum EnvironmentType {
    None,
    Specify,
    File,
}

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LanguageProject {
    id: String,
    pub path: PathBuf,
    comment: String,
    pub bin_bin: String,
    pub bin_version: String,
    pub bin_path: String,
    is_service: bool,
    command_type: CommandType,
    run_command: String,
    run_file: String,
    project_port: u32,
    #[serde(default)]
    additional_project_ports: Vec<u32>,
    config_path: Vec<ProjectFile>,
    log_path: Vec<ProjectFile>,
    pid_path: String,
    is_sudo: bool,
    env_var_type: EnvironmentType,
    env_var: String,
    env_file: String,
    // Terminal intent is per click. Legacy true values must not affect later launches.
    #[serde(skip_deserializing)]
    run_in_terminal: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    launch_preset: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    launch_script: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    launch_managed: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    launch_php_bin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    launch_php_version: Option<String>,
    // Optimistic lock for the editor's config file, never a stored permission.
    #[serde(default, skip_serializing)]
    launch_revision: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectPortInputs {
    id: String,
    primary: String,
    additional: Option<Vec<String>>,
    quick_primary: String,
}

// The full editor uses JSON literals. Inline editing starts with String(value ?? '').
// Both are read-only projections of this revision, never fields of a Save request.
impl ProjectPortInputs {
    fn new(id: &str, primary: Option<&Value>, additional: Option<&Value>) -> Self {
        fn literal(value: &Value) -> String {
            // JSON.parse supplies JS numbers, including integer-valued decimal and exponent forms.
            match value.as_f64() {
                Some(0.0) => "0".into(),
                Some(n) if n.fract() == 0.0 && n.abs() < 1e21 => n.to_string(),
                _ => value.to_string(),
            }
        }
        fn quick(value: &Value) -> String {
            match value {
                Value::Null => String::new(),
                Value::String(s) => s.clone(),
                Value::Object(_) => "[object Object]".into(),
                Value::Array(items) => items.iter().map(quick).collect::<Vec<_>>().join(","),
                _ => literal(value),
            }
        }
        Self {
            id: id.to_owned(),
            primary: primary.map(literal).unwrap_or_default(),
            quick_primary: primary.map(quick).unwrap_or_default(),
            additional: match additional {
                None => Some(Vec::new()),
                Some(Value::Array(items)) => Some(items.iter().map(literal).collect()),
                Some(_) => None,
            },
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectList {
    revision: String,
    /// Only this save response can ask the interactive UI to dispatch the stopped ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    terminal_restart: Option<String>,
    items: Vec<LanguageProject>,
    port_inputs: Vec<ProjectPortInputs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    environment_error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    directory_warning: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    shell_warning: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NoArgs {}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProjectId {
    id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ProjectAction {
    id: String,
    expected_path: Option<PathBuf>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GroupProject {
    id: String,
    path: PathBuf,
    label: String,
    port: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    terminal_revision: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct GroupProjectsQuery {
    #[serde(default)]
    include_terminal_revision: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Save {
    #[serde(default)]
    interactive_restart: bool,
    #[serde(default)]
    full_edit: bool,
    #[serde(default)]
    shell_directory: Option<PathBuf>,
    #[cfg(any(windows, test))]
    shell_resolution: Option<windows::Resolution>,
    revision: String,
    project: LanguageProject,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RegisteredProject {
    revision: String,
    id: String,
}

#[derive(Clone, Copy, PartialEq)]
enum Edit {
    Save {
        full: bool,
        interactive_restart: bool,
    },
    Remove,
    #[cfg(any(windows, test))]
    Created,
}

impl Edit {
    fn full(self) -> bool {
        match self {
            Self::Save { full, .. } => full,
            Self::Remove => false,
            #[cfg(any(windows, test))]
            Self::Created => true,
        }
    }
}

fn valid_project_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

fn project_id() -> Result<String> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|e| Error::new("random", e))?;
    Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
}

impl LanguageProject {
    // Decode a view of stored data only. Zero is never a link or a valid service
    // port. Keep the original JSON in Snapshot and the Save request type strict.
    fn from_stored(mut row: Value) -> Result<(Self, Option<ProjectPortInputs>)> {
        fn port(value: &Value) -> u32 {
            match value.as_f64() {
                Some(n) if (1.0..=65535.0).contains(&n) && n.fract() == 0.0 => n as u32,
                _ => 0,
            }
        }
        let fields = row
            .as_object_mut()
            .ok_or_else(|| Error::new("projects", "Invalid stored record"))?;
        let primary = fields.insert("projectPort".into(), Value::from(0));
        let additional = fields.remove("additionalProjectPorts");
        let mut project: Self =
            serde_json::from_value(row).map_err(|e| Error::new("projects", e))?;
        project.project_port = primary.as_ref().map_or(0, port);
        project.additional_project_ports = match &additional {
            None => Vec::new(),
            Some(Value::Array(ports)) => ports.iter().map(port).collect(),
            Some(_) => vec![0],
        };
        let inputs = (!project.valid_ports())
            .then(|| ProjectPortInputs::new(&project.id, primary.as_ref(), additional.as_ref()));
        Ok((project, inputs))
    }

    fn valid_ports(&self) -> bool {
        let mut ports = BTreeSet::new();
        std::iter::once(&self.project_port)
            .chain(&self.additional_project_ports)
            .all(|p| (1..=65535).contains(p) && ports.insert(*p))
    }

    fn validate(&mut self) -> Result<()> {
        if !self.path.is_absolute() || !self.path.is_dir() {
            return Err(Error::new(
                "argument",
                "Choose an existing absolute project directory",
            ));
        }
        self.path = self.path.canonicalize()?;
        if !self.is_service {
            return Ok(());
        }
        let command = match self.command_type {
            CommandType::Command => &self.run_command,
            CommandType::File => &self.run_file,
        };
        if command.trim().is_empty() {
            return Err(Error::new(
                "argument",
                "A service project needs a command or a run file",
            ));
        }
        if !self.valid_ports() {
            return Err(Error::new(
                "argument",
                "Project ports must be unique and between 1 and 65535",
            ));
        }
        Ok(())
    }
}

/// Original ProjectItem records can predate IDs and form defaults.
/// Normalize only the imported copy. Validate against the same typed view
/// used by project listing before publishing anything to projects.json.
pub fn prepare_desktop_projects(module: &str, rows: &mut [Value]) -> Result<()> {
    stored_runtime::identify(rows, module)?;
    for row in rows.iter_mut() {
        stored_runtime::defaults(row, module);
    }
    Snapshot {
        runtime: None,
        revision: String::new(),
        rows: rows.to_vec(),
    }
    .result()
    .map(|_| ())
}

struct Snapshot {
    runtime: Option<String>,
    revision: String,
    // Keep future and imported fields in untouched records when editing this list.
    rows: Vec<serde_json::Value>,
}

impl Snapshot {
    fn result(self) -> Result<ProjectList> {
        let mut items = Vec::with_capacity(self.rows.len());
        let mut port_inputs = Vec::new();
        for row in self.rows {
            let (project, inputs) = stored_runtime::view(row, self.runtime.as_deref())?;
            items.push(project);
            port_inputs.extend(inputs);
        }
        let mut ids = BTreeSet::new();
        if items.iter().any(|p| p.id.is_empty() || !ids.insert(&p.id)) {
            return Err(Error::new(
                "projects",
                "Invalid or duplicate stored project ID",
            ));
        }
        Ok(ProjectList {
            revision: self.revision,
            terminal_restart: None,
            items,
            port_inputs,
            environment_error: None,
            directory_warning: None,
            shell_warning: None,
        })
    }

    fn position(&self, id: &str) -> Result<usize> {
        self.rows
            .iter()
            .position(|r| r["id"].as_str() == Some(id))
            .ok_or_else(|| Error::new("missing", "Project registration no longer exists"))
    }
}

pub trait ProjectRuntime {
    /// Additional IDE offered by this language's project menu.
    fn project_editor(&self) -> Option<ProjectEditor> {
        None
    }
    /// Track a runtime supplied by PATH without changing the command or environment.
    #[cfg(unix)]
    fn inherited_runtime(&self, _path: Option<&std::ffi::OsStr>) -> Result<Option<PathBuf>> {
        Ok(None)
    }
    fn known(&self, bin: &Path) -> Result<(String, PathBuf)>;
    /// The caller has already resolved the exact verified installation.
    fn same_version(&self, stored: &str, current: &str) -> bool {
        stored == current
    }
    fn verify<'a>(&self, project: &'a LanguageProject) -> Result<&'a Path>;
    #[cfg(unix)]
    fn aliases(&self, _project: &LanguageProject) -> &[&str] {
        &[]
    }
    #[cfg(unix)]
    fn interactive_sudo(&self) -> bool {
        false
    }
    #[cfg(unix)]
    fn project_pid_file(&self) -> bool {
        false
    }
    #[cfg(target_os = "macos")]
    fn interactive_sudo_in_groups(&self) -> bool {
        false
    }
    #[cfg(target_os = "macos")]
    fn interactive_sudo_on_edit(&self) -> bool {
        false
    }
    /// Preserve opaque legacy port data when a preset editor only edits the primary port.
    fn primary_port_only(&self) -> bool {
        false
    }
    /// A full edit in the language project dialog restarts an active service.
    /// Other consumers may retain their process for a note-only change.
    fn restart_on_full_edit(&self) -> bool {
        false
    }
    fn save_project_config(
        &self,
        _project: &LanguageProject,
        _full_edit: bool,
        _revision: Option<&str>,
    ) -> Result<()> {
        Ok(())
    }
    #[cfg(unix)]
    fn project_defaults(
        &self,
        _bin: &Path,
        _variables: &mut std::collections::BTreeMap<String, String>,
    ) -> Result<()> {
        Ok(())
    }
    #[cfg(unix)]
    fn configure_environment(
        &self,
        _bin: &Path,
        _environment: &mut std::collections::BTreeMap<std::ffi::OsString, std::ffi::OsString>,
    ) -> Result<()> {
        Ok(())
    }
    #[cfg(unix)]
    fn script_command(
        &self,
        _project: &LanguageProject,
        _path: &Path,
        _bin: &Path,
    ) -> Result<Option<std::process::Command>> {
        Ok(None)
    }
}

/// Check the application's current entitlement without storing credentials in a project.
pub type ProjectEntitlement = std::sync::Arc<dyn Fn() -> Result<bool> + Send + Sync>;

pub struct LanguageProjects {
    runtime_defaults: bool,
    prepare_row: Option<fn(&mut Value)>,
    sync_quick_edits: bool,
    active_license: ProjectEntitlement,
    owner: flyenv_shared::managed::ManagedDirectory,
    project_lock: std::sync::Mutex<()>,
    picked_files: std::sync::Mutex<std::collections::VecDeque<PickedBinding>>,
    runs: run::ProjectRuns,
    #[cfg(any(windows, test))]
    windows: windows::Windows,
}
impl LanguageProjects {
    pub fn new(owner: flyenv_shared::managed::ManagedDirectory) -> Self {
        Self::with_entitlement(owner, std::sync::Arc::new(|| Ok(false)))
    }
    pub fn with_entitlement(
        owner: flyenv_shared::managed::ManagedDirectory,
        active_license: ProjectEntitlement,
    ) -> Self {
        Self {
            owner,
            active_license,
            runtime_defaults: false,
            prepare_row: None,
            sync_quick_edits: false,
            project_lock: Default::default(),
            picked_files: Default::default(),
            runs: Default::default(),
            #[cfg(any(windows, test))]
            windows: Default::default(),
        }
    }
    pub fn with_runtime_defaults(mut self) -> Self {
        self.runtime_defaults = cfg!(target_os = "macos");
        self
    }
    /// Normalize a module's legacy rows in memory. The on-disk revision stays
    /// authoritative until a user edit is validated and committed.
    pub fn with_row_preparation(mut self, prepare: fn(&mut Value)) -> Self {
        self.prepare_row = Some(prepare);
        self
    }
    /// Some preset owners regenerate launch files even when only a port
    /// or a comment changes. Keep their quick edits distinct from full edits.
    pub fn with_quick_environment(mut self) -> Self {
        self.sync_quick_edits = true;
        self
    }
    /// A language's downloads and projects share the same exclusive directory lease.
    pub fn owner(&self) -> &flyenv_shared::managed::ManagedDirectory {
        &self.owner
    }
    pub fn root(&self) -> &Path {
        &self.owner.path
    }
    pub fn shutdown(&self) -> Result<()> {
        self.runs.shutdown()
    }
    pub fn project_directory(&self, id: &str) -> Result<PathBuf> {
        let _guard = lock(&self.project_lock)?;
        let snapshot = self.project_snapshot(&self.project_file()?)?;
        let row = &snapshot.rows[snapshot.position(id)?];
        row["path"]
            .as_str()
            .map(PathBuf::from)
            .ok_or_else(|| Error::new("projects", "Invalid registered path"))
    }

    fn project_file(&self) -> Result<PathBuf> {
        let root = &self.owner.path;
        if root.canonicalize()? != *root {
            return Err(Error::new("ownership", root.display()));
        }
        let path = root.join("projects.json");
        if !path.is_symlink() && !path.try_exists()? {
            files::DeferredDefaults::check(&path)?;
            let mut file = tempfile::NamedTempFile::new_in(root)?;
            file.write_all(b"[]")?;
            file.as_file().sync_all()?;
            file.persist_noclobber(&path).map_err(|e| e.error)?;
        }
        files::checked_private_file(&path, root)
    }
    fn project_snapshot(&self, path: &Path) -> Result<Snapshot> {
        let doc = files::read_config(path, &self.owner.path)?;
        let mut rows: Vec<Value> =
            serde_json::from_str(&doc.text).map_err(|e| Error::new("projects", e))?;
        let runtime = self
            .runtime_defaults
            .then(|| self.owner.path.file_name())
            .flatten()
            .and_then(|name| name.to_str())
            .map(str::to_owned);
        if let Some(module) = &runtime {
            stored_runtime::identify(&mut rows, module)?;
        }
        if let Some(prepare) = self.prepare_row {
            rows.iter_mut().for_each(prepare);
        }
        Ok(Snapshot {
            runtime,
            revision: doc.revision,
            rows,
        })
    }
    fn uses_windows_shell(&self) -> bool {
        #[cfg(any(windows, test))]
        return cfg!(windows) || self.windows.start.is_some();
        #[cfg(not(any(windows, test)))]
        false
    }
    fn update_projects(
        &self,
        runtime: &dyn ProjectRuntime,
        revision: String,
        id: &str,
        edit: Edit,
        shell_directory: Option<&Path>,
        change: impl FnOnce(&mut Snapshot) -> Result<Option<String>>,
    ) -> Result<ProjectList> {
        let guard = lock(&self.project_lock)?;
        let path = self.project_file()?;
        let mut snapshot = self.project_snapshot(&path)?;
        if snapshot.revision != revision {
            return Err(Error::new(
                "conflict",
                "Project list changed. Reload before saving",
            ));
        }
        // Validate the existing list before changing even a different row.
        let before = Snapshot {
            runtime: snapshot.runtime.clone(),
            revision: String::new(),
            rows: snapshot.rows.clone(),
        }
        .result()?;
        let config_revision = change(&mut snapshot)?;
        let text =
            serde_json::to_string_pretty(&snapshot.rows).map_err(|e| Error::new("projects", e))?;
        let mut next = snapshot.result()?;
        drop(guard);
        let full_edit = edit.full();
        let updated = next.items.iter().find(|item| item.id == id);
        let binding = if id.is_empty() {
            next.items.first()
        } else {
            updated.filter(|item| {
                full_edit
                    || self.sync_quick_edits
                    || before
                        .items
                        .iter()
                        .find(|row| row.id == id)
                        .is_some_and(|old| {
                            old.path != item.path
                                || old.bin_bin != item.bin_bin
                                || old.bin_version != item.bin_version
                                || old.bin_path != item.bin_path
                        })
            })
        };
        let shell_confirmed = shell_directory.is_some();
        let changing_path = updated.is_some_and(|item| {
            before
                .items
                .iter()
                .any(|row| row.id == id && row.path != item.path)
        });
        if let Some(item) = binding {
            if shell_directory.is_some_and(|dir| dir != item.path) {
                return Err(Error::new(
                    "conflict",
                    "The project directory changed while awaiting confirmation",
                ));
            }
            self.shell_approval(&item.path, shell_confirmed)?;
        }
        #[cfg(any(windows, test))]
        if self.uses_windows_shell() && id.is_empty() {
            let item = binding.ok_or_else(|| Error::new("projects", "Missing project"))?;
            let identity = item.id.clone();
            if edit == Edit::Created {
                // The SDK already created a project. Preserve this separate,
                // validated registration if the later Shell step is declined.
                next.revision = {
                    let _guard = lock(&self.project_lock)?;
                    files::save_private_config_after(
                        &path,
                        &self.owner.path,
                        &text,
                        &revision,
                        || runtime.save_project_config(item, full_edit, config_revision.as_deref()),
                    )?
                    .revision
                };
                return self.prepare_windows(runtime, next, identity, None, None, full_edit);
            }
            return self.prepare_windows(
                runtime,
                next,
                identity,
                Some(text),
                config_revision.as_deref(),
                full_edit,
            );
        }
        let mut warning = None;
        let mut directory_warning = None;
        let persist = || {
            let _guard = lock(&self.project_lock)?;
            let configure = |item: &LanguageProject| {
                runtime.save_project_config(item, full_edit, config_revision.as_deref())
            };
            let save = || {
                files::save_private_config_after(&path, &self.owner.path, &text, &revision, || {
                    if let Some(item) = updated {
                        configure(item)?;
                    }
                    Ok(())
                })
            };
            let mut pending = None;
            let saved = if id.is_empty() {
                // Stage the registration before touching user files. The original
                // macOS file warning is nonfatal but must never imply shell trust.
                files::save_private_config_after(&path, &self.owner.path, &text, &revision, || {
                    let item = binding.ok_or_else(|| Error::new("projects", "Missing project"))?;
                    configure(item)?;
                    match self.write_environment(runtime, item) {
                        Ok(()) => {
                            pending =
                                self.update_shell(&item.id, Some(&item.path), shell_confirmed)?
                        }
                        Err(error) => warning = Some(error.to_string()),
                    }
                    Ok(())
                })
            } else if updated.is_none() {
                pending = self.update_shell(id, None, false)?;
                save()
            } else {
                // Retire this row's previous trust with the path change. A failure
                // preparing the new environment cannot re-authorize a stale path.
                let doc = if changing_path && let Some(edit) = self.update_shell(id, None, false)? {
                    directory_warning = edit.warning.clone();
                    edit.finish(save())?
                } else {
                    save()?
                };
                if let Some(item) = binding
                    && !self.uses_windows_shell()
                {
                    let sync = self
                        .write_environment(runtime, item)
                        .and_then(|()| self.update_shell(id, Some(&item.path), shell_confirmed));
                    if let Err(error) = sync {
                        warning = Some(error.to_string());
                    }
                }
                Ok(doc)
            };
            let saved = match pending {
                Some(edit) => {
                    directory_warning = edit.warning.clone();
                    edit.finish(saved)
                }
                None => saved,
            }?;
            Ok(saved.revision)
        };
        #[cfg(any(windows, test))]
        let update_environment = binding.is_some();
        let (revision, terminal_restart) =
            self.commit_registration(runtime, id, &revision, updated, edit, persist)?;
        next.revision = revision;
        next.terminal_restart = terminal_restart.then(|| id.to_owned());
        next.directory_warning = directory_warning;
        #[cfg(any(windows, test))]
        if self.uses_windows_shell() && update_environment {
            return self.prepare_windows(runtime, next, id.into(), None, None, full_edit);
        }
        next.environment_error = warning;
        Ok(next)
    }
    fn save_project(&self, runtime: &dyn ProjectRuntime, request: Save) -> Result<ProjectList> {
        let edit = Edit::Save {
            full: request.full_edit,
            interactive_restart: request.interactive_restart,
        };
        self.save_entry(runtime, request, edit)
    }

    fn save_entry(
        &self,
        runtime: &dyn ProjectRuntime,
        request: Save,
        edit: Edit,
    ) -> Result<ProjectList> {
        #[cfg(any(windows, test))]
        if let Some(resolution) = request.shell_resolution {
            // No caller-supplied path, command or project field can replace a
            // previously validated registration during a choice.
            return self.resolve_windows(runtime, resolution);
        }
        let primary_only = matches!(edit, Edit::Save { full: true, .. })
            && runtime.primary_port_only()
            && !request.project.id.is_empty();
        self.update_projects(
            runtime,
            request.revision,
            &request.project.id.clone(),
            edit,
            request.shell_directory.as_deref(),
            |s| {
                let mut project = request.project;
                if primary_only {
                    project.additional_project_ports.clear();
                }
                let requested_path = project.path.clone();
                project.validate()?;
                let new = project.id.is_empty();
                let pos = if new {
                    None
                } else {
                    Some(s.position(&project.id)?)
                };
                // An unchanged form field cannot authorize a newly substituted symlink.
                if requested_path != project.path
                    && pos.is_some_and(|i| {
                        s.rows[i]["path"].as_str().map(Path::new) == Some(requested_path.as_path())
                    })
                {
                    return Err(Error::new(
                        "ownership",
                        "Project directory changed. Select the intended directory again",
                    ));
                }
                let previous = pos.and_then(|i| s.rows[i]["binBin"].as_str());
                let reselected = previous == Some(&project.bin_bin)
                    && !project.bin_version.is_empty()
                    && pos.is_some_and(|i| s.rows[i]["binVersion"] != project.bin_version);
                if !project.bin_bin.is_empty() && (previous != Some(&project.bin_bin) || reselected)
                {
                    let (version, dir) = runtime.known(Path::new(&project.bin_bin))?;
                    if reselected && version != project.bin_version {
                        return Err(Error::new(
                            "selection",
                            "The selected version changed. Refresh installed versions",
                        ));
                    }
                    project.bin_version = version;
                    project.bin_path = dir.to_string_lossy().into_owned();
                } else if let Some(index) = pos.filter(|_| !project.bin_bin.is_empty()) {
                    project.bin_version = s.rows[index]["binVersion"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned();
                    project.bin_path = s.rows[index]["binPath"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned();
                } else {
                    project.bin_version.clear();
                    project.bin_path.clear();
                }
                if new {
                    if s.rows.len() >= 3 && !(self.active_license)()? {
                        return Err(Error::new(
                            "license",
                            "A license is required for more than three projects",
                        ));
                    }
                    project.id = project_id()?;
                }
                let mut row =
                    serde_json::to_value(&project).map_err(|e| Error::new("projects", e))?;
                self.grant_picked_files(&mut row, pos.map(|i| &s.rows[i]))?;
                if let Some(i) = pos {
                    let current = s.rows[i]
                        .as_object_mut()
                        .ok_or_else(|| Error::new("projects", "Invalid stored record"))?;
                    if let serde_json::Value::Object(mut fields) = row {
                        // Hidden controls cannot repair or replace stored port values.
                        if !project.is_service {
                            fields.remove("projectPort");
                            fields.remove("additionalProjectPorts");
                        } else if primary_only
                            || (project.additional_project_ports.is_empty()
                                && !current.contains_key("additionalProjectPorts"))
                        {
                            // Old projects did not have this field. An existing array
                            // explicitly cleared by the user must still be written as [].
                            fields.remove("additionalProjectPorts");
                        }
                        for key in ["configPath", "logPath"] {
                            if let (Some(old), Some(new)) = (
                                current.get(key).and_then(serde_json::Value::as_array),
                                fields
                                    .get_mut(key)
                                    .and_then(serde_json::Value::as_array_mut),
                            ) {
                                // Private metadata from newer versions stays on unchanged bindings.
                                for file in new {
                                    if let Some(saved) = old.iter().find(|p| {
                                        p["path"] == file["path"] && p["name"] == file["name"]
                                    }) {
                                        let mut merged = saved.clone();
                                        if let Some(obj) = merged.as_object_mut() {
                                            obj.remove("selectedForProject");
                                            if let Some(grant) = file.get("selectedForProject") {
                                                obj.insert(
                                                    "selectedForProject".into(),
                                                    grant.clone(),
                                                );
                                            }
                                        }
                                        *file = merged;
                                    }
                                }
                            }
                        }
                        current.extend(fields);
                    }
                } else {
                    s.rows.insert(0, row);
                }
                Ok(project.launch_revision)
            },
        )
    }
    pub fn operations<'a>(&'a self, runtime: &'a dyn ProjectRuntime) -> Vec<ModuleOperation<'a>> {
        self.operations_with_opener(runtime, actions::launch)
    }

    /// The native host controls dispatch. Client input cannot specify an executable or arguments.
    pub fn operations_with_opener<'a>(
        &'a self,
        runtime: &'a dyn ProjectRuntime,
        open: impl Fn(std::process::Command) -> Result<()> + 'a,
    ) -> Vec<ModuleOperation<'a>> {
        let open = std::rc::Rc::new(open);
        let dispatch = open.clone();
        vec![
            ModuleOperation::new("projectTerminal", move |request: RegisteredProject| {
                self.project_terminal(runtime, request, &*dispatch)?;
                Ok(true)
            }),
            ModuleOperation::new("moveProject", |request| self.move_project(request)),
            ModuleOperation::new("openProject", move |request| {
                open(self.open_command(runtime, request)?)?;
                Ok(true)
            }),
            ModuleOperation::new("groupProjects", |query: GroupProjectsQuery| {
                let _guard = lock(&self.project_lock)?;
                let snapshot = self.project_snapshot(&self.project_file()?)?.result()?;
                #[cfg(target_os = "macos")]
                let include_terminal_revision =
                    query.include_terminal_revision && runtime.interactive_sudo_in_groups();
                #[cfg(not(target_os = "macos"))]
                let include_terminal_revision = {
                    let _ = query.include_terminal_revision;
                    false
                };
                Ok(snapshot
                    .items
                    .into_iter()
                    .filter(|p| p.is_service && p.path.is_dir())
                    .map(|p| GroupProject {
                        id: p.id,
                        path: p.path,
                        label: p.comment,
                        port: p.project_port,
                        terminal_revision: (include_terminal_revision && p.is_sudo)
                            .then(|| snapshot.revision.clone()),
                    })
                    .collect::<Vec<_>>())
            }),
            ModuleOperation::new("projectFiles", |p: ProjectId| self.project_files(&p.id)),
            ModuleOperation::new("projectStatuses", |_: NoArgs| self.runs.statuses()),
            ModuleOperation::new("projectStart", move |p: ProjectAction| {
                self.control_project(runtime, &p.id, true, p.expected_path.as_deref())
            }),
            ModuleOperation::new("projectStop", move |p: ProjectAction| {
                self.control_project(runtime, &p.id, false, p.expected_path.as_deref())
            }),
            ModuleOperation::new("projects", |_: NoArgs| {
                let _guard = lock(&self.project_lock)?;
                let mut snapshot = self.project_snapshot(&self.project_file()?)?.result()?;
                match self.sync_shell_list() {
                    Ok(warning) => snapshot.directory_warning = warning,
                    Err(error) => snapshot.environment_error = Some(error.to_string()),
                }
                Ok(snapshot)
            }),
            ModuleOperation::new("saveProject", move |request: Save| {
                self.save_project(runtime, request)
            }),
            ModuleOperation::new("removeProject", move |request: RegisteredProject| {
                self.update_projects(
                    runtime,
                    request.revision,
                    &request.id,
                    Edit::Remove,
                    None,
                    |s| {
                        let i = s.position(&request.id)?;
                        s.rows.remove(i);
                        Ok(None)
                    },
                )
            }),
        ]
    }
}

#[cfg(test)]
mod environment_tests;
