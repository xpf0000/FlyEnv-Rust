use crate::NginxModule;
use flyenv_module_api::{
    files::{ConfigFile, LogChunk, LogCursor},
    module::{
        ConfigProvider, LogProvider, ModuleManifest, ServiceProvider, SoftwareModule,
        VersionProvider,
    },
    service::{Installation, ServiceAction, ServiceStatus},
};
use flyenv_shared::Result;
use std::path::{Path, PathBuf};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "nginx",
    capabilities: &["service", "versions", "config", "logs", "terminal"],
};

impl ServiceProvider for NginxModule {
    fn scan(&self, directories: &[PathBuf]) -> Result<Vec<Installation>> {
        NginxModule::scan(self, directories)
    }
    fn status(&self) -> Result<ServiceStatus> {
        NginxModule::status(self)
    }
    fn control(&self, action: ServiceAction, executable: Option<&Path>) -> Result<ServiceStatus> {
        NginxModule::control(self, action, executable)
    }
    fn check(&self, executable: &Path) -> Result<String> {
        self.check_config(executable)
    }
}

impl ConfigProvider for NginxModule {
    fn read(&self) -> Result<ConfigFile> {
        self.read_config()
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        self.save_config(text, revision)
    }
}
impl LogProvider for NginxModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        self.logs(kind, cursor)
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        self.clear_log(kind)
    }
}

impl SoftwareModule for NginxModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn service(&self) -> Option<&dyn ServiceProvider> {
        Some(self)
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self)
    }
    fn versions(&self) -> Option<&dyn VersionProvider> {
        Some(self)
    }
    fn preferences(
        &self,
    ) -> Option<&dyn flyenv_module_api::preferences::VersionPreferencesProvider> {
        Some(self)
    }
    fn homebrew_formula(&self) -> Option<&'static str> {
        Some(crate::HOMEBREW_FORMULA)
    }
    fn shutdown(&self) -> Result<()> {
        self.shutdown_operations()
    }
}

impl NginxModule {
    pub(crate) fn shutdown_operations(&self) -> Result<()> {
        let download = self.transfer.shutdown(std::time::Duration::from_secs(8));
        let service = (|| {
            let _operation = flyenv_shared::lock(&self.operations)?;
            self.stop().map(|_| ())
        })();
        download.and(service)
    }
}
