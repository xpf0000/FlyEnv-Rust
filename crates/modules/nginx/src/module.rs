use crate::NginxModule;
use flyenv_module_api::{
    files::{ConfigFile, LogChunk, LogCursor},
    module::{
        CheckProvider, ConfigProvider, InstallationProvider, LogProvider, ModuleManifest,
        ServiceProvider, SoftwareModule, VersionProvider,
    },
    service::{Installation, ServiceAction, ServiceStatus},
};
use flyenv_shared::Result;
use std::path::{Path, PathBuf};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "nginx",
    capabilities: &[
        "installations",
        "packageCatalog",
        "check",
        "service",
        "versions",
        "config",
        "logs",
        "terminal",
    ],
};

impl InstallationProvider for NginxModule {
    fn installation_revision(&self) -> u64 {
        self.installed_revision
            .load(std::sync::atomic::Ordering::Acquire)
    }
    fn scan(&self, directories: &[PathBuf]) -> Result<Vec<Installation>> {
        let deadline = flyenv_platform::scan::deadline();
        flyenv_platform::scan::with_deadline(deadline, || {
            self.environment.generation();
            self.scan_in_batch(directories, &Default::default())
        })
    }
    fn scan_in_batch(
        &self,
        directories: &[PathBuf],
        batch: &flyenv_shared::directory_batch::DirectoryBatch,
    ) -> Result<Vec<Installation>> {
        self.discover_versions(directories, batch)?.verified()
    }
    fn scan_report_in_batch(
        &self,
        directories: &[PathBuf],
        batch: &flyenv_shared::directory_batch::DirectoryBatch,
    ) -> Result<flyenv_module_api::service::InstallationScan> {
        self.discover_versions(directories, batch)
    }
}

impl ServiceProvider for NginxModule {
    fn status(&self) -> Result<ServiceStatus> {
        NginxModule::status(self)
    }
    fn control(&self, action: ServiceAction, executable: Option<&Path>) -> Result<ServiceStatus> {
        NginxModule::control(self, action, executable)
    }
}

impl CheckProvider for NginxModule {
    fn check(&self, executable: &Path) -> Result<String> {
        self.check_config(executable)
    }
}

impl ConfigProvider for NginxModule {
    fn default_text(&self) -> Result<Option<String>> {
        #[cfg(target_os = "macos")]
        {
            let path = self.config().with_file_name("nginx.conf.default");
            if !path.is_symlink() && !path.try_exists()? {
                return Ok(None);
            }
            let file = flyenv_core::files::checked_private_file(&path, &self.root)?;
            let template = flyenv_core::files::read_config(&file, &self.root)?;
            self.restore_template(template).map(Some)
        }
        #[cfg(not(target_os = "macos"))]
        Ok(Some(crate::FACTORY.to_owned()))
    }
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
        self.clear_log(kind, None)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        self.clear_log(kind, Some(id))
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct NoArgs {}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct LogPathArgs {
    kind: String,
}

impl SoftwareModule for NginxModule {
    // The manual removal dialog can also reveal a managed package that lost its binary.
    #[cfg(target_os = "macos")]
    fn service_data_directory(&self, bin: &Path) -> Result<PathBuf> {
        let invalid = || crate::Error::new("ownership", "Select a managed Nginx directory");
        let packages = self.packages();
        let dir = bin.ancestors().nth(2).ok_or_else(invalid)?;
        let version = dir
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_prefix("nginx-"))
            .filter(|version| crate::scan::valid_version(version))
            .ok_or_else(invalid)?;
        if dir.parent() != Some(packages.as_path()) || bin != dir.join("sbin/nginx") {
            return Err(invalid());
        }
        crate::download::removal_identity(&packages, dir, version)?;
        Ok(dir.to_owned())
    }

    fn managed_files(
        &self,
        _version: Option<&str>,
        _bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        if logs {
            Ok(vec![
                ("error".into(), self.log_path("error")?),
                ("access".into(), self.log_path("access")?),
            ])
        } else {
            Ok(vec![("main".into(), self.config())])
        }
    }

    fn operations(&self) -> Vec<flyenv_module_api::module::ModuleOperation<'_>> {
        use flyenv_module_api::module::ModuleOperation;
        vec![
            ModuleOperation::new("versionProfile", |_: NoArgs| self.version_profile()),
            ModuleOperation::new("packageRoot", |_: NoArgs| Ok(self.packages())),
            ModuleOperation::new("prefix", |_: NoArgs| Ok(self.prefix())),
            ModuleOperation::new("logPath", |args: LogPathArgs| self.log_path(&args.kind)),
        ]
    }
    fn package_catalog(&self) -> Option<flyenv_module_api::package_catalog::CatalogSpec> {
        Some(flyenv_module_api::package_catalog::CatalogSpec {
            package: "nginx",
            #[cfg(target_os = "macos")]
            port_package: Some(flyenv_module_api::package_catalog::PortQuery {
                installed: Some(|name| port_installed(Path::new("/opt/local/sbin"), name)),
                .."nginx".into()
            }),
            #[cfg(not(target_os = "macos"))]
            port_package: None,
            brew_lookup: flyenv_module_api::package_catalog::BrewLookup::Direct,
            row_actions: true,
            official_brew: None,
            port_description: "High-performance HTTP(S) server",
            port_version: None,
            port_companions: None,
        })
    }
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn check_provider(&self) -> Option<&dyn CheckProvider> {
        Some(self)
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

#[test]
fn managed_files_nginx_does_not_recreate_missing_documents() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let module = NginxModule::open(temp.path().into())?;
    let config = module.config();
    std::fs::remove_file(&config)?;
    assert_eq!(
        module.managed_files(None, None, false)?,
        [("main".into(), config.clone())]
    );
    assert_eq!(
        module.managed_files(None, None, true)?,
        [
            ("error".into(), module.prefix().join("logs/error.log")),
            ("access".into(), module.prefix().join("logs/access.log")),
        ]
    );
    assert!(!config.exists());
    assert_eq!(std::fs::read_dir(module.prefix().join("logs"))?.count(), 0);
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn macos_factory_and_restore_are_private_and_preserve_edits() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let module = NginxModule::open(temp.path().into())?;
    let main = module.config();
    let default = main.with_file_name("nginx.conf.default");
    let text = std::fs::read_to_string(&main)?;
    assert!(text.contains("keepalive_timeout  120;"));
    assert!(
        !text
            .lines()
            .any(|line| line.trim_start().starts_with("listen "))
    );
    assert_eq!(std::fs::read_to_string(&default)?, text);
    assert_eq!(
        std::fs::metadata(main.with_file_name("mime.types"))?.len(),
        5231
    );
    assert!(main.with_file_name("fastcgi_params").is_file());
    let staged = crate::sites::with_site_include(&text);
    std::fs::write(&main, &staged)?;
    assert_eq!(module.default_text()?, Some(staged));
    std::fs::write(&main, "# custom")?;
    std::fs::write(&default, "# custom default")?;
    drop(module);
    let reopened = NginxModule::open(temp.path().into())?;
    assert_eq!(
        reopened.default_text()?.as_deref(),
        Some("# custom default")
    );
    assert_eq!(std::fs::read_to_string(&main)?, "# custom");
    std::fs::remove_file(&default)?;
    assert_eq!(reopened.default_text()?, None);
    std::os::unix::fs::symlink(&main, &default)?;
    assert!(reopened.default_text().is_err());
    Ok(())
}

#[cfg(target_os = "macos")]
fn port_installed(sbin: &Path, name: &str) -> bool {
    sbin.join(name).exists()
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn port_presence_tracks_the_exact_package_without_running_it() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let sbin = dir.path();
    let file = sbin.join("nginx12");
    std::fs::write(&file, b"not executable")?;
    assert!(port_installed(sbin, "nginx12"));
    assert!(!port_installed(sbin, "nginx"));
    assert!(!port_installed(sbin, "nginx1"));
    std::os::unix::fs::symlink(&file, sbin.join("nginx"))?;
    assert!(port_installed(sbin, "nginx"));
    std::fs::remove_file(file)?;
    assert!(!port_installed(sbin, "nginx"));
    assert!(!port_installed(sbin, "nginx12"));
    Ok(())
}
