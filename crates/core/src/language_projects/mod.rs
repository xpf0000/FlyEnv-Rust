//! Revision-checked project registration. Project files and child processes have separate owners.
mod actions;
pub use actions::ProjectEditor;
mod documents;
use documents::PickedBinding;
mod run;
#[cfg(test)]
mod stored_ports_tests;
use crate::files;
use flyenv_module_api::module::ModuleOperation;
use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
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
    bin_path: String,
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
}

#[derive(Serialize)]
struct ProjectList {
    revision: String,
    items: Vec<LanguageProject>,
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
struct GroupProject {
    id: String,
    path: PathBuf,
    label: String,
    port: u32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Save {
    revision: String,
    project: LanguageProject,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RegisteredProject {
    revision: String,
    id: String,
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
    fn from_stored(mut row: serde_json::Value) -> Result<Self> {
        use serde_json::Value;
        fn inspect(port: &mut Value) {
            if !matches!(port.as_u64(), Some(1..=65535)) {
                *port = Value::from(0);
            }
        }
        if let Some(fields) = row.as_object_mut() {
            inspect(fields.entry("projectPort").or_insert(Value::Null));
            // An absent list predates support for extra ports. An explicitly
            // malformed list must remain visible until the user corrects it.
            if let Some(extra) = fields.get_mut("additionalProjectPorts") {
                match extra {
                    Value::Array(ports) => ports.iter_mut().for_each(inspect),
                    _ => *extra = Value::Array(vec![Value::from(0)]),
                }
            }
        }
        serde_json::from_value(row).map_err(|e| Error::new("projects", e))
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
        let mut ports = BTreeSet::new();
        for port in std::iter::once(&self.project_port).chain(&self.additional_project_ports) {
            if !(1..=65535).contains(port) || !ports.insert(*port) {
                return Err(Error::new(
                    "argument",
                    "Project ports must be unique and between 1 and 65535",
                ));
            }
        }
        Ok(())
    }
}

struct Snapshot {
    revision: String,
    // Keep future and imported fields in untouched records when editing this list.
    rows: Vec<serde_json::Value>,
}

impl Snapshot {
    fn result(self) -> Result<ProjectList> {
        let items: Vec<LanguageProject> = self
            .rows
            .into_iter()
            .map(LanguageProject::from_stored)
            .collect::<Result<_>>()?;
        let mut ids = BTreeSet::new();
        if items.iter().any(|p| p.id.is_empty() || !ids.insert(&p.id)) {
            return Err(Error::new(
                "projects",
                "Invalid or duplicate stored project ID",
            ));
        }
        Ok(ProjectList {
            revision: self.revision,
            items,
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
    fn known(&self, bin: &Path) -> Result<(String, PathBuf)>;
    fn verify<'a>(&self, project: &'a LanguageProject) -> Result<&'a Path>;
    #[cfg(unix)]
    fn aliases(&self, _project: &LanguageProject) -> &[&str] {
        &[]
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
pub struct LanguageProjects {
    owner: flyenv_shared::managed::ManagedDirectory,
    project_lock: std::sync::Mutex<()>,
    picked_files: std::sync::Mutex<std::collections::VecDeque<PickedBinding>>,
    runs: run::ProjectRuns,
}
impl LanguageProjects {
    pub fn new(owner: flyenv_shared::managed::ManagedDirectory) -> Self {
        Self {
            owner,
            project_lock: Default::default(),
            picked_files: Default::default(),
            runs: Default::default(),
        }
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
            let mut file = tempfile::NamedTempFile::new_in(root)?;
            file.write_all(b"[]")?;
            file.as_file().sync_all()?;
            file.persist_noclobber(&path).map_err(|e| e.error)?;
        }
        files::checked_private_file(&path, root)
    }
    fn project_snapshot(&self, path: &Path) -> Result<Snapshot> {
        let doc = files::read_config(path, &self.owner.path)?;
        let rows = serde_json::from_str(&doc.text).map_err(|e| Error::new("projects", e))?;
        Ok(Snapshot {
            revision: doc.revision,
            rows,
        })
    }
    fn update_projects(
        &self,
        runtime: &dyn ProjectRuntime,
        revision: String,
        id: &str,
        change: impl FnOnce(&mut Snapshot) -> Result<()>,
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
        Snapshot {
            revision: String::new(),
            rows: snapshot.rows.clone(),
        }
        .result()?;
        change(&mut snapshot)?;
        let text =
            serde_json::to_string_pretty(&snapshot.rows).map_err(|e| Error::new("projects", e))?;
        let mut next = snapshot.result()?;
        drop(guard);
        let persist = || {
            let _guard = lock(&self.project_lock)?;
            files::save_config(&path, &self.owner.path, &text, &revision).map(|doc| doc.revision)
        };
        let updated = next.items.iter().find(|item| item.id == id);
        next.revision = self.commit_registration(runtime, id, &revision, updated, persist)?;
        Ok(next)
    }
    fn save_project(&self, runtime: &dyn ProjectRuntime, request: Save) -> Result<ProjectList> {
        self.update_projects(
            runtime,
            request.revision,
            &request.project.id.clone(),
            |s| {
                let mut project = request.project;
                project.validate()?;
                let new = project.id.is_empty();
                let pos = if new {
                    None
                } else {
                    Some(s.position(&project.id)?)
                };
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
                    if s.rows.len() >= 3 {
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
                Ok(())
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
            ModuleOperation::new("groupProjects", |_: NoArgs| {
                let _guard = lock(&self.project_lock)?;
                let rows = self
                    .project_snapshot(&self.project_file()?)?
                    .result()?
                    .items;
                Ok(rows
                    .into_iter()
                    .filter(|p| p.is_service && p.path.is_dir())
                    .map(|p| GroupProject {
                        id: p.id,
                        path: p.path,
                        label: p.comment,
                        port: p.project_port,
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
                self.project_snapshot(&self.project_file()?)?.result()
            }),
            ModuleOperation::new("saveProject", move |request: Save| {
                self.save_project(runtime, request)
            }),
            ModuleOperation::new("removeProject", move |request: RegisteredProject| {
                self.update_projects(runtime, request.revision, &request.id, |s| {
                    let i = s.position(&request.id)?;
                    s.rows.remove(i);
                    Ok(())
                })
            }),
        ]
    }
}
