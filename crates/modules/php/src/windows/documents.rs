//! Php.win/index.ts selects php.ini next to the verified CGI executable.
//! The installation owns its documents. Project-file keys keep their separate
//! checks and can never confer access to an application-owned file.
mod access;
mod logs;
mod resume;
use flyenv_core::files::windows::Revision as IniRevision;
pub use flyenv_core::files::windows::{Readback, Resume, Write};
use resume::Next;
mod observe;
use super::{Php, ca_path, initialize};
use crate::disabled;
pub use access::{FileAccess, FileRole};
use flyenv_core::{
    files,
    windows_installations::{Projects, Source},
};
use flyenv_module_api::{
    files::ConfigFile,
    module::{
        ConfigProvider, InstallationProvider, LogProvider, ModuleManifest, ModuleOperation,
        SoftwareModule,
    },
    preferences::VersionPreferencesProvider,
    service::{Installation, ServiceStatus},
};
use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FunctionList {
    #[serde(flatten)]
    settings: disabled::Settings,
    ini_available: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Select {
    bin: PathBuf,
    document: Option<String>,
    #[serde(default, rename = "errorLog")]
    error_log: bool,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Target {
    kind: String,
    series: String,
    socket: String,
    log_kind: String,
    slow_log_kind: String,
    error_log_kind: String,
}

fn key(row: &Installation, kind: &str) -> String {
    let digest = format!(
        "{:x}",
        Sha256::digest(row.bin.as_os_str().as_encoded_bytes())
    );
    format!("php:{}-{}:{kind}", &digest[..16], row.version)
}
fn conflict() -> Error {
    Error::new(
        "conflict",
        "The PHP document changed. Reopen it before saving",
    )
}

#[derive(Default)]
struct Documents {
    edits: BTreeMap<String, IniRevision>,
    // One selection per CGI. A later drawer gets a new key when the
    // directive changes, so an old confirmation cannot follow it.
    logs: BTreeMap<String, (String, PathBuf)>,
}

pub struct PhpModule {
    projects: Arc<Projects<Php>>,
    files: Arc<Mutex<Documents>>,
    access: Option<FileAccess>,
}

impl PhpModule {
    pub fn new(projects: Projects<Php>, access: Option<FileAccess>) -> Self {
        Self {
            projects: Arc::new(projects),
            files: Arc::default(),
            access,
        }
    }
    fn bin(&self, bin: &Path) -> Result<Installation> {
        self.projects.installed_row(|row| row.bin == bin)
    }
    fn resolve(&self, target: &str, kind: &str) -> Result<Installation> {
        self.projects.installed_row(|row| key(row, kind) == target)
    }
    fn initialize(&self, row: &Installation) -> Result<()> {
        // Missing ini initialization is ordinary I/O, independent of the menu's
        // later read/write authorization.
        initialize(self.projects.owner(), &row.install_dir)
    }
    fn target(&self, req: Select) -> Result<Target> {
        if req.document.as_deref().is_some_and(|s| s != "ini") {
            return Err(Error::new(
                "unsupported_capability",
                "PHP-FPM configuration",
            ));
        }
        let row = self.bin(&req.bin)?;
        let mut error_log_kind = key(&row, "error");
        if req.error_log {
            let mut state = lock(&self.files)?;
            self.initialize(&row)?;
            let path = self.error_path(&row)?;
            let stamp = format!("{:x}", Sha256::digest(path.as_os_str().as_encoded_bytes()));
            state
                .logs
                .insert(error_log_kind.clone(), (stamp.clone(), path));
            error_log_kind = format!("{error_log_kind}@{stamp}");
        }
        Ok(Target {
            kind: key(&row, "ini"),
            series: row.version.split('.').take(2).collect::<Vec<_>>().join("."),
            socket: String::new(),
            log_kind: String::new(),
            slow_log_kind: String::new(),
            error_log_kind,
        })
    }
    fn ini_text(&self, row: &Installation) -> Result<String> {
        let read = self.read_checked(&row.install_dir.join("php.ini"), FileRole::Ini, None)?;
        files::config_text(&read.bytes)
    }
    fn disabled(&self, request: disabled::Row) -> Result<FunctionList> {
        let _guard = lock(&self.files)?;
        let row = self.bin(&request.bin)?;
        // The independent suggestion editor remains available even when
        // the ordinary fork cannot locate or read this installation's ini.
        let ini = self.initialize(&row).and_then(|()| self.ini_text(&row));
        Ok(FunctionList {
            ini_available: ini.is_ok(),
            settings: disabled::settings(
                self.projects.workspace.root(),
                ini.as_deref().unwrap_or(""),
            )?,
        })
    }
    fn save_disabled(&self, edit: disabled::Edit) -> Result<bool> {
        let _guard = lock(&self.files)?;
        let row = self.bin(&edit.bin)?;
        // The original rereads the complete ini once, including unrelated
        // edits, before merging the selected functions.
        let path = row.install_dir.join("php.ini");
        let read = self.read_checked(&path, FileRole::Ini, Some((&row, Next::Merge(&edit))))?;
        self.merge_disabled(&row, &path, &edit, read)
    }
    fn merge_disabled(
        &self,
        row: &Installation,
        path: &Path,
        edit: &disabled::Edit,
        read: Readback,
    ) -> Result<bool> {
        let text = files::config_text(&read.bytes)?;
        let next = edit.apply(&text)?;
        if next != text {
            self.save_checked(
                row,
                path,
                &IniRevision::from_read(&read)?,
                &next,
                Next::Disabled,
            )?;
        }
        Ok(true)
    }
    fn opened(
        edits: &mut Documents,
        path: PathBuf,
        kind: &str,
        read: Readback,
    ) -> Result<ConfigFile> {
        let text = files::config_text(&read.bytes)?;
        let snapshot = IniRevision::from_read(&read)?;
        let revision = snapshot.revision(kind);
        edits.edits.insert(kind.to_owned(), snapshot);
        Ok(ConfigFile {
            path,
            text,
            revision,
        })
    }
}

impl ConfigProvider for PhpModule {
    fn read(&self) -> Result<ConfigFile> {
        self.projects.workspace.read()
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        if !target.starts_with("php:") {
            return self.projects.workspace.read_target(target);
        }
        let mut edits = lock(&self.files)?;
        let row = self.resolve(target, "ini")?;
        self.initialize(&row)?;
        let path = row.install_dir.join("php.ini");
        let read = self.read_checked(&path, FileRole::Ini, Some((&row, Next::Editor(target))))?;
        Self::opened(&mut edits, path, target, read)
    }
    fn config_path_for_reveal(&self, target: &str) -> Result<PathBuf> {
        if !target.starts_with("php:") {
            return self.projects.workspace.config_path_for_reveal(target);
        }
        let _guard = lock(&self.files)?;
        let row = self.resolve(target, "ini")?;
        files::checked_private_file(&row.install_dir.join("php.ini"), &row.install_dir)
    }
    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        if !target.starts_with("php:") {
            return self.projects.workspace.default_for_target(target);
        }
        let _guard = lock(&self.files)?;
        let row = self.resolve(target, "ini")?;
        let path = row.install_dir.join("php.ini.default");
        match self.read_checked(&path, FileRole::DefaultIni, Some((&row, Next::Default))) {
            Ok(snapshot) => files::config_text(&snapshot.bytes).map(Some),
            Err(e) if e.code == "missing" => Ok(None),
            Err(e) => Err(e),
        }
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        if !revision.starts_with("php:") {
            return self.projects.workspace.save(text, revision);
        }
        let mut edits = lock(&self.files)?;
        let (kind, _) = revision.split_once('|').ok_or_else(conflict)?;
        let row = self.resolve(kind, "ini")?;
        let path = row.install_dir.join("php.ini");
        // A restored editor may carry a valid revision from an older process.
        // In that case reconstruct its format under the same read checks.
        let restored;
        let before = if let Some(entry) = edits.edits.get(kind) {
            entry
        } else {
            let read = self.read_checked(
                &path,
                FileRole::Ini,
                Some((&row, Next::Restore { revision, text })),
            )?;
            restored = IniRevision::from_read(&read)?;
            &restored
        };
        if before.revision(kind) != revision {
            return Err(conflict());
        }
        let saved = self.save_checked(&row, &path, before, text, Next::Editor(kind))?;
        Self::opened(&mut edits, path, kind, saved)
    }
}

impl SoftwareModule for PhpModule {
    fn manifest(&self) -> ModuleManifest {
        Php::MODULE
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        self.projects.installations()
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        self.projects.preferences()
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self)
    }
    fn picked_project_file(
        &self,
        project: &Path,
        kind: &str,
        path: &Path,
    ) -> Result<(PathBuf, String)> {
        self.projects.picked_project_file(project, kind, path)
    }
    fn shutdown(&self) -> Result<()> {
        self.projects.shutdown()
    }
    fn owned_project_statuses(&self) -> Result<Vec<ServiceStatus>> {
        self.projects.owned_project_statuses()
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        let mut operations = self.projects.operations();
        operations.extend([
            ModuleOperation::new("documentTarget", |request| self.target(request)),
            ModuleOperation::new("documentState", |request| self.document_state(request)),
            ModuleOperation::new("initCaCert", |_: Empty| {
                let _guard = lock(&self.files)?;
                ca_path(self.projects.owner())
            }),
            ModuleOperation::new("disabledFunctions", |request| self.disabled(request)),
            ModuleOperation::new("saveDisabledFunctions", |request| {
                self.save_disabled(request)
            }),
            ModuleOperation::new("saveFunctionCandidates", |request| {
                disabled::store_candidates(self.projects.workspace.root(), &self.files, request)
            }),
        ]);
        operations
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests;
