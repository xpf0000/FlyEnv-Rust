//! A module advertises only capabilities it implements.
use crate::{
    download::{Progress, ReleaseInfo},
    files::{ConfigFile, LogChunk, LogCursor},
    service::{Installation, ServiceAction, ServiceStatus},
};
use flyenv_shared::Result;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleManifest {
    pub type_flag: &'static str,
    pub capabilities: &'static [&'static str],
}

pub trait InstallationProvider: Send + Sync {
    /// Some service rows expose a distinct command-line program.
    fn command_path<'a>(&self, item: &'a Installation) -> Option<&'a Path> {
        Some(&item.bin)
    }
    /// Only this provider can supply an optional interpreter for an alias.
    fn alias_interpreter(&self) -> Option<&'static str> {
        None
    }
    /// A provider may initialize its own files after a confirmed binding.
    /// The caller never retries the machine write if this best-effort step fails.
    #[cfg(windows)]
    fn path_committed(&self, _item: &Installation) -> Result<()> {
        Ok(())
    }
    fn needs_python_shims(&self) -> bool {
        false
    }

    /// Called again inside the command environment transaction, so that a
    /// pending removal cannot race the creation of a PATH entry or alias.
    #[cfg(any(windows, unix))]
    fn check_command_target(&self, _bin: &Path) -> Result<()> {
        #[cfg(target_os = "linux")]
        return Err(flyenv_shared::Error::new(
            "unsupported_capability",
            "commandEnvironment",
        ));
        #[cfg(not(target_os = "linux"))]
        Ok(())
    }

    /// Advances when this provider publishes or removes managed software.
    fn installation_revision(&self) -> u64 {
        0
    }
    fn scan(&self, directories: &[PathBuf]) -> Result<Vec<Installation>>;

    fn scan_report_in_batch(
        &self,
        directories: &[PathBuf],
        batch: &flyenv_shared::directory_batch::DirectoryBatch,
    ) -> Result<crate::service::InstallationScan> {
        Ok(crate::service::InstallationScan {
            items: self.scan_in_batch(directories, batch)?,
            issues: vec![],
        })
    }

    /// Modules that enumerate common directories share this query's filesystem snapshot.
    fn scan_in_batch(
        &self,
        directories: &[PathBuf],
        _batch: &flyenv_shared::directory_batch::DirectoryBatch,
    ) -> Result<Vec<Installation>> {
        self.scan(directories)
    }
}

/// Runtime connection details verified by the owner, independent of unsaved or pending configuration.
pub struct LocalDatabaseEndpoint {
    pub port: u16,
    pub socket_directory: PathBuf,
    pub user: &'static str,
}

pub trait ServiceProvider: Send + Sync {
    /// A repeated explicit start may restart the selected instance.
    fn restart_on_repeated_start(&self) -> bool {
        false
    }
    /// A TCP-only database can report its live listener without inventing a user or socket.
    fn database_tcp_endpoint(
        &self,
        _status: &ServiceStatus,
    ) -> Result<Option<std::net::SocketAddr>> {
        Ok(None)
    }
    fn database_endpoint(&self, _status: &ServiceStatus) -> Result<Option<LocalDatabaseEndpoint>> {
        Ok(None)
    }
    fn status(&self) -> Result<ServiceStatus>;
    /// Include all owned instances, even when a different version is selected.
    fn owned_statuses(&self) -> Result<Vec<ServiceStatus>> {
        self.status().map(|status| vec![status])
    }
    /// Opt in only when the provider can stop exactly the confirmed generation.
    fn supports_upgrade_stop(&self) -> bool {
        false
    }
    fn stop_for_upgrade(&self, _bin: &Path, _pid: u32, _generation: u64) -> Result<()> {
        Err(flyenv_shared::Error::new(
            "unsupported_capability",
            "Stop this service manually before upgrading",
        ))
    }
    /// MCPTools.start_service supplies a version without renderer extension
    /// arguments. Most providers already use exactly this invocation.
    fn start_from_mcp(&self, executable: &Path) -> Result<ServiceStatus> {
        self.control(ServiceAction::StartVersion, Some(executable))
    }
    fn control(&self, action: ServiceAction, executable: Option<&Path>) -> Result<ServiceStatus>;
}

pub trait CheckProvider: Send + Sync {
    fn check(&self, executable: &Path) -> Result<String>;
}
pub trait ConfigProvider: Send + Sync {
    fn default_text(&self) -> Result<Option<String>> {
        Ok(None)
    }
    fn read(&self) -> Result<ConfigFile>;
    fn read_target(&self, _target: &str) -> Result<ConfigFile> {
        self.read()
    }
    /// The module may validate a reveal target without fetching protected contents.
    fn config_path_for_reveal(&self, target: &str) -> Result<PathBuf> {
        Ok(self.read_target(target)?.path)
    }
    fn default_for_target(&self, _target: &str) -> Result<Option<String>> {
        self.default_text()
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile>;
}
pub trait LogProvider: Send + Sync {
    fn log_path_for_reveal(&self, kind: &str) -> Result<PathBuf> {
        let chunk = self.read_log(kind, None)?;
        if !chunk.exists {
            return Err(flyenv_shared::Error::new(
                "missing",
                "Log file does not exist",
            ));
        }
        Ok(chunk.path)
    }
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk>;
    fn clear(&self, kind: &str) -> Result<LogChunk>;
    fn clear_confirmed(&self, _kind: &str, _id: &str) -> Result<LogChunk> {
        Err(flyenv_shared::Error::new(
            "unsupported_capability",
            "Identity-checked log clear",
        ))
    }
}
pub trait VersionProvider: Send + Sync {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>>;
    /// Re-read a previously admitted installation without accessing the release feed.
    fn removal_identity(&self, _version: &str) -> Result<Option<String>> {
        Err(flyenv_shared::Error::new(
            "unsupported_capability",
            "Local installation receipt",
        ))
    }
    fn install(&self, version: &str) -> Result<Progress>;
    fn progress(&self) -> Result<Progress>;
    fn progress_for(&self, _version: &str) -> Result<Progress> {
        self.progress()
    }
    fn cancel(&self) -> Result<Progress>;
    /// A managed directory removal needs the user's exact text on both sides of the bridge.
    fn requires_delete_phrase(&self) -> bool {
        false
    }
    fn uninstall(&self, version: &str) -> Result<()>;
    /// Return a warning only when the removal committed but some cleanup failed.
    fn uninstall_confirmed(
        &self,
        version: &str,
        _identity: Option<&str>,
    ) -> Result<Option<String>> {
        self.uninstall(version)?;
        Ok(None)
    }
}

type OperationHandler<'a> = dyn Fn(&str) -> Result<String> + 'a;

/// An explicitly exported method bound to one built-in module instance.
pub struct ModuleOperation<'a> {
    pub name: &'static str,
    call: Box<OperationHandler<'a>>,
}

impl<'a> ModuleOperation<'a> {
    pub fn new<A: serde::de::DeserializeOwned, R: Serialize>(
        name: &'static str,
        invoke: impl Fn(A) -> Result<R> + 'a,
    ) -> Self {
        Self {
            name,
            call: Box::new(move |body| {
                let args = serde_json::from_str(body).map_err(|e| {
                    flyenv_shared::Error::new(
                        if e.is_syntax() || e.is_eof() {
                            "json"
                        } else {
                            "argument"
                        },
                        e,
                    )
                })?;
                serde_json::to_string(&invoke(args)?)
                    .map_err(|e| flyenv_shared::Error::new("json", e))
            }),
        }
    }

    pub fn invoke(&self, body: &str) -> Result<String> {
        (self.call)(body)
    }
}

pub trait SoftwareModule: Send + Sync {
    fn manifest(&self) -> ModuleManifest;
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        None
    }
    fn check_provider(&self) -> Option<&dyn CheckProvider> {
        None
    }
    /// Only the native picker adapter calls this after the user selects an existing file.
    /// Resolve an installation's module-owned data directory for the native opener.
    fn service_data_directory(&self, _bin: &Path) -> Result<PathBuf> {
        Err(flyenv_shared::Error::new(
            "unsupported_capability",
            "service data directory",
        ))
    }
    /// The native host supplies a directory returned by the OS folder picker.
    fn picked_service_data_directory(&self, _bin: &Path, _path: &Path) -> Result<PathBuf> {
        Err(flyenv_shared::Error::new(
            "unsupported_capability",
            "service data directory selection",
        ))
    }
    /// Read one credential of the confirmed running console for the native clipboard.
    fn console_credential(&self, _generation: u64, _secret: bool) -> Result<String> {
        Err(flyenv_shared::Error::new(
            "unsupported_capability",
            "console credentials",
        ))
    }
    /// Register directories supplied by the native picker or native drop event.
    fn add_selected_directories(&self, _paths: &[PathBuf]) -> Result<()> {
        Err(flyenv_shared::Error::new(
            "unsupported_capability",
            "sharing selected directories",
        ))
    }
    fn picked_creation_directory(&self, _path: &Path) -> Result<PathBuf> {
        Err(flyenv_shared::Error::new(
            "unsupported_capability",
            "project creation",
        ))
    }
    fn picked_project_file(
        &self,
        _project: &Path,
        _kind: &str,
        _file: &Path,
    ) -> Result<(PathBuf, String)> {
        Err(flyenv_shared::Error::new(
            "unsupported_capability",
            "project files",
        ))
    }
    /// Project commands can depend on a shell environment with no provable installation.
    fn owned_project_statuses(&self) -> Result<Vec<ServiceStatus>> {
        Err(flyenv_shared::Error::new(
            "unsupported_capability",
            "projectServices",
        ))
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        Vec::new()
    }
    fn service(&self) -> Option<&dyn ServiceProvider> {
        None
    }
    /// Most modules use the regular service provider for approved MCP calls.
    /// An independent MCP lifecycle does not grant desktop service routes.
    fn mcp_service(&self) -> Option<&dyn ServiceProvider> {
        self.service()
    }
    /// Project file names and paths without creating, importing or editing them.
    fn managed_files(
        &self,
        _version: Option<&str>,
        _bin: Option<&Path>,
        _logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        Ok(Vec::new())
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        None
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        None
    }
    fn versions(&self) -> Option<&dyn VersionProvider> {
        None
    }
    fn preferences(&self) -> Option<&dyn crate::preferences::VersionPreferencesProvider> {
        None
    }
    fn package_catalog(&self) -> Option<crate::package_catalog::CatalogSpec> {
        None
    }
    /// A source may show an empty catalog without permitting searches or package changes.
    fn empty_package_catalog(&self, _source: crate::package_catalog::PackageSource) -> bool {
        false
    }
    /// Secondary catalogs may declare additional tap names. This grants no
    /// formula rights to the module's primary installation catalog.
    fn additional_taps(&self) -> &'static [&'static str] {
        &[]
    }
    #[cfg(target_os = "macos")]
    fn related_packages(&self) -> Option<&dyn crate::package_catalog::related::Provider> {
        None
    }
    fn homebrew_formula(&self) -> Option<&'static str> {
        None
    }
    fn shutdown(&self) -> Result<()> {
        Ok(())
    }
}
