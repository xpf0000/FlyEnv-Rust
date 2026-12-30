//! Registered project files and the two output streams of its owned process group.
use super::LanguageProjects;
use super::{LanguageProject, ProjectFile};
use crate::files;
use flyenv_module_api::{
    files::{ConfigFile, LogChunk, LogCursor},
    module::{ConfigProvider, LogProvider},
};
use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Config,
    Environment,
    Log,
    Stdout,
    Stderr,
}

#[derive(Serialize)]
pub(super) struct ProjectDocument {
    name: String,
    key: String,
    path: PathBuf,
}
#[derive(Serialize)]
pub(super) struct ProjectFiles {
    configs: Vec<ProjectDocument>,
    environment: [ProjectDocument; 1],
    logs: Vec<ProjectDocument>,
}

pub(crate) struct PickedBinding {
    root: PathBuf,
    field: String,
    path: PathBuf,
    selection: String,
}

impl LanguageProjects {
    pub fn accept_picked_file(
        &self,
        project: &Path,
        kind: &str,
        file: &Path,
    ) -> Result<(PathBuf, String)> {
        if !matches!(kind, "configPath" | "logPath")
            || !project.is_absolute()
            || !project.is_dir()
            || !file.is_absolute()
        {
            return Err(Error::new(
                "argument",
                "Choose an existing project and file",
            ));
        }
        let project = project.canonicalize()?;
        let path = file.canonicalize()?;
        let parent = path
            .parent()
            .ok_or_else(|| Error::new("argument", "Select a file"))?;
        self.permit_user_file(&path, kind == "configPath")?;
        files::checked_private_file(&path, parent)?;
        let selection = super::project_id()?;
        if !path.starts_with(&project) {
            let mut pending = lock(&self.picked_files)?;
            // Draft selections are in-memory only. A grant is persisted with its matching saved binding.
            pending.push_back(PickedBinding {
                root: project,
                field: kind.to_owned(),
                path: path.clone(),
                selection: selection.clone(),
            });
            if pending.len() > 256 {
                pending.pop_front();
            }
        }
        Ok((path, selection))
    }

    pub fn permit_user_file(&self, path: &Path, config: bool) -> Result<()> {
        if self
            .owner
            .path
            .parent()
            .is_some_and(|root| path.starts_with(root))
            || (cfg!(unix)
                && config
                && ["/etc", "/private/etc", "/opt/local"]
                    .iter()
                    .any(|p| path.starts_with(p)))
        {
            return Err(Error::new(
                "permission",
                "This application or system file is protected",
            ));
        }
        Ok(())
    }

    pub(super) fn grant_picked_files(
        &self,
        row: &mut serde_json::Value,
        old: Option<&serde_json::Value>,
    ) -> Result<()> {
        let project = PathBuf::from(
            row["path"]
                .as_str()
                .ok_or_else(|| Error::new("projects", "Missing project directory"))?,
        );
        let pending = lock(&self.picked_files)?;
        for kind in ["configPath", "logPath"] {
            if let Some(files) = row[kind].as_array_mut() {
                for file in files {
                    let selection = file.as_object_mut().and_then(|row| row.remove("selection"));
                    let Some(name) = file["path"].as_str() else {
                        continue;
                    };
                    let path = Path::new(name);
                    if !path.is_absolute() || path.starts_with(&project) {
                        continue;
                    }
                    let issued = selection
                        .as_ref()
                        .and_then(|s| s.as_str())
                        .is_some_and(|s| {
                            pending.iter().any(|p| {
                                p.root == project
                                    && p.field == kind
                                    && p.path == path
                                    && p.selection == s
                            })
                        });
                    let previously = old.is_some_and(|prev| {
                        prev["path"] == serde_json::json!(project)
                            && prev[kind].as_array().is_some_and(|rows| {
                                rows.iter().any(|f| {
                                    f["path"] == name
                                        && f["selectedForProject"] == serde_json::json!(project)
                                })
                            })
                    });
                    if previously || issued {
                        file["selectedForProject"] = serde_json::json!(project);
                    }
                }
            }
        }
        Ok(())
    }

    fn stored_project(&self, id: &str) -> Result<LanguageProject> {
        let doc = self.project_snapshot(&self.project_file()?)?;
        let index = doc.position(id)?;
        let (project, _) =
            super::stored_runtime::view(doc.rows[index].clone(), doc.runtime.as_deref())?;
        Ok(project)
    }

    fn describe(
        &self,
        project: &LanguageProject,
        kind: Kind,
        index: usize,
    ) -> Result<ProjectDocument> {
        let output = |ext: &str| {
            self.owner
                .path
                .join("project-logs")
                .join(format!("{}.{ext}.log", project.id))
        };
        let (name, path) = match kind {
            Kind::Environment => {
                if index != 0 {
                    return Err(Error::new("argument", "Invalid project environment index"));
                }
                // This is a fixed document, independent of configPath and the launch envFile.
                (".flyenv".into(), project.path.join(".flyenv"))
            }
            Kind::Config | Kind::Log => {
                let items = if kind == Kind::Config {
                    &project.config_path
                } else {
                    &project.log_path
                };
                let ProjectFile { name, path, .. } = items
                    .get(index)
                    .ok_or_else(|| Error::new("missing", "The file binding was removed"))?;
                let path = project.path.join(path);
                let name = if name.is_empty() {
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned()
                } else {
                    name.clone()
                };
                (name, path)
            }
            Kind::Stdout | Kind::Stderr => {
                if index != 0 || !super::valid_project_id(&project.id) {
                    return Err(Error::new("projects", "Invalid project output identity"));
                }
                if kind == Kind::Stdout {
                    ("stdout".into(), output("out"))
                } else {
                    ("stderr".into(), output("err"))
                }
            }
        };
        // A stale action cannot follow a reordered entry or a different project directory.
        let key = serde_json::to_string(&(&project.id, kind, index, &path))
            .map_err(|e| Error::new("projects", e))?;
        Ok(ProjectDocument { name, path, key })
    }

    pub(super) fn project_files(&self, id: &str) -> Result<ProjectFiles> {
        let _files = lock(&self.project_lock)?;
        let project = self.stored_project(id)?;
        let configs = (0..project.config_path.len())
            .map(|i| self.describe(&project, Kind::Config, i))
            .collect::<Result<_>>()?;
        let mut logs = vec![
            self.describe(&project, Kind::Stdout, 0)?,
            self.describe(&project, Kind::Stderr, 0)?,
        ];
        for i in 0..project.log_path.len() {
            logs.push(self.describe(&project, Kind::Log, i)?);
        }
        Ok(ProjectFiles {
            configs,
            environment: [self.describe(&project, Kind::Environment, 0)?],
            logs,
        })
    }

    // Caller holds project_lock through I/O so a registration cannot change underneath an action.
    fn bound_file(&self, key: &str, config: bool) -> Result<(PathBuf, PathBuf)> {
        let (id, kind, index, _): (String, Kind, usize, PathBuf) = serde_json::from_str(key)
            .map_err(|_| Error::new("argument", "Choose a registered project file"))?;
        if matches!(kind, Kind::Config | Kind::Environment) != config {
            return Err(Error::new("argument", "Wrong project file kind"));
        }
        let project = self.stored_project(&id)?;
        let doc = self.describe(&project, kind, index)?;
        if doc.key != key {
            return Err(Error::new(
                "conflict",
                "Project file binding changed. Reopen its drawer",
            ));
        }
        let path = doc.path;
        let root = if matches!(kind, Kind::Stdout | Kind::Stderr) {
            self.owner.path.clone()
        } else {
            self.permit_user_file(&path, config)?;
            if project.path.canonicalize()? != project.path
                || !project.path.is_dir()
                || path.components().any(|c| matches!(c, Component::ParentDir))
            {
                return Err(Error::new("ownership", "Project path changed"));
            }
            if path.starts_with(&project.path) {
                project.path
            } else {
                let doc = self.project_snapshot(&self.project_file()?)?;
                let row = &doc.rows[doc.position(&id)?];
                let field = if config { "configPath" } else { "logPath" };
                if row[field][index]["selectedForProject"] != serde_json::json!(project.path) {
                    return Err(Error::new(
                        "permission",
                        "Choose this external file in the project's file picker",
                    ));
                }
                path.parent()
                    .ok_or_else(|| Error::new("argument", "Choose a regular file"))?
                    .to_path_buf()
            }
        };
        if path.is_symlink() {
            return Err(Error::new(
                "ownership",
                "Project documents cannot be symbolic links",
            ));
        }
        if config || path.try_exists()? {
            files::checked_private_file(&path, &root)?;
        }
        Ok((path, root))
    }

    fn config_revision(key: &str, doc: &ConfigFile) -> Result<String> {
        Ok(format!(
            "{key}\n{}\n{}",
            files::file_id(&doc.path.metadata()?)?,
            doc.revision
        ))
    }
}

impl ConfigProvider for LanguageProjects {
    fn read(&self) -> Result<ConfigFile> {
        Err(Error::new("selection", "Select a project configuration"))
    }
    fn read_target(&self, key: &str) -> Result<ConfigFile> {
        let _files = lock(&self.project_lock)?;
        let (path, root) = self.bound_file(key, true)?;
        let mut doc = files::read_config(&path, &root)?;
        doc.revision = Self::config_revision(key, &doc)?;
        Ok(doc)
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _files = lock(&self.project_lock)?;
        let (key, _) = revision
            .split_once('\n')
            .ok_or_else(|| Error::new("conflict", "Reload the project file before saving"))?;
        let (path, root) = self.bound_file(key, true)?;
        let _env = (path.file_name().is_some_and(|name| name == ".flyenv"))
            .then(|| lock(&super::environment::EDIT))
            .transpose()?;
        let current = files::read_config(&path, &root)?;
        if Self::config_revision(key, &current)? != revision {
            return Err(Error::new(
                "conflict",
                "Project configuration changed. Reload before saving",
            ));
        }
        let mut saved = files::save_private_config(&path, &root, text, &current.revision)?;
        saved.revision = Self::config_revision(key, &saved)?;
        Ok(saved)
    }
}

impl LogProvider for LanguageProjects {
    fn read_log(&self, key: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _files = lock(&self.project_lock)?;
        let (path, root) = self.bound_file(key, false)?;
        files::read_log(&path, &root, key, cursor)
    }
    fn clear(&self, key: &str) -> Result<LogChunk> {
        let _files = lock(&self.project_lock)?;
        let (path, root) = self.bound_file(key, false)?;
        files::clear_log(&path, &root, key)
    }
}
