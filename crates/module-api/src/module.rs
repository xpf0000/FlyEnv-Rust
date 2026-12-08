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

pub trait ServiceProvider: Send + Sync {
    fn scan(&self, directories: &[PathBuf]) -> Result<Vec<Installation>>;
    fn status(&self) -> Result<ServiceStatus>;
    fn control(&self, action: ServiceAction, executable: Option<&Path>) -> Result<ServiceStatus>;
    fn check(&self, executable: &Path) -> Result<String>;
}
pub trait ConfigProvider: Send + Sync {
    fn read(&self) -> Result<ConfigFile>;
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile>;
}
pub trait LogProvider: Send + Sync {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk>;
    fn clear(&self, kind: &str) -> Result<LogChunk>;
}
pub trait VersionProvider: Send + Sync {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>>;
    fn install(&self, version: &str) -> Result<Progress>;
    fn progress(&self) -> Result<Progress>;
    fn cancel(&self) -> Result<Progress>;
    fn uninstall(&self, version: &str) -> Result<()>;
}

pub trait SoftwareModule: Send + Sync {
    fn manifest(&self) -> ModuleManifest;
    fn service(&self) -> Option<&dyn ServiceProvider> {
        None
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
    fn homebrew_formula(&self) -> Option<&'static str> {
        None
    }
    fn shutdown(&self) -> Result<()> {
        Ok(())
    }
}
