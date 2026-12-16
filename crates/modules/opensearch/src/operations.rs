use super::*;
use flyenv_module_api::service::Phase;
use flyenv_platform::process::process_arguments;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selected {
    bin: PathBuf,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Switch {
    bin: PathBuf,
    enable: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Certificate {
    bin: PathBuf,
    ca_cert: PathBuf,
    ca_key: PathBuf,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Directory {
    bin: PathBuf,
    directory: PathBuf,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Running {
    bin: PathBuf,
    pid: u32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Open {
    bin: PathBuf,
    pid: u32,
    generation: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

impl OpenSearchModule {
    fn backend(&self, bin: &Path, pid: u32) -> Result<panel::Backend> {
        self.admitted()?;
        let install = self.installation(bin)?;
        let mut owner = lock(&self.service)?;
        let status = owner.observe("OpenSearch")?;
        if status.state != Phase::Running
            || status.pid != Some(pid)
            || status.bin.as_deref() != Some(bin)
            || !owner.owns_group_member(pid)
            || !startup::server(&process_arguments(pid)?.1, &install.home, &install.config)
        {
            return Err(Error::new("superseded", "OpenSearch instance changed"));
        }
        Ok(panel::Backend {
            bin: bin.into(),
            pid,
            version: install.version,
            config: install.config,
        })
    }
    fn configure_tls(&self, args: Certificate) -> Result<tls::LocalTlsResult> {
        let busy = || Error::new("inUse", "Stop OpenSearch before configuring TLS");
        let _guard = self.operation.try_lock().map_err(|_| busy())?;
        let _files = lock(&self.files)?;
        let install = self.installation(&args.bin)?;
        let issued = tls::configure(&install.config, &args.ca_cert, &args.ca_key, || {
            self.admitted()?;
            install.verify()?;
            if self.status()?.bin.as_deref() == Some(&args.bin) && lock(&self.service)?.has_child()
            {
                return Err(busy());
            }
            startup::ensure_stopped(&install.config)
        })?;
        let id = flyenv_core::files::file_id(&issued.directory.metadata()?)?;
        lock(&self.issued_directories)?.insert(args.bin, (issued.directory.clone(), id));
        Ok(issued)
    }
    fn open_issued(&self, args: Directory) -> Result<bool> {
        let install = self.installation(&args.bin)?;
        let path = args.directory;
        let record = lock(&self.issued_directories)?;
        if path.parent() != Some(install.config.join("flyenv-tls").as_path())
            || path.canonicalize()? != path
            || !path.is_dir()
            || record.get(&args.bin)
                != Some(&(
                    path.clone(),
                    flyenv_core::files::file_id(&path.metadata()?)?,
                ))
        {
            return Err(Error::new("ownership", "TLS directory changed"));
        }
        let result = flyenv_platform::command::command_output(
            std::process::Command::new("/usr/bin/open").arg(&path),
            std::time::Duration::from_secs(8),
        )?;
        if !result.status.success() {
            return Err(Error::new("open", "Cannot open the certificate directory"));
        }
        Ok(true)
    }
    pub(super) fn actions(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("documentTarget", |a: Selected| self.target(&a.bin)),
            ModuleOperation::new("fetchDevModeState", |a: Selected| {
                self.development(&a.bin, None)
            }),
            ModuleOperation::new("applyDevMode", |a: Switch| {
                self.development(&a.bin, Some(a.enable))
            }),
            ModuleOperation::new("configureLocalTLS", |a: Certificate| self.configure_tls(a)),
            ModuleOperation::new("openTlsDirectory", |a: Directory| self.open_issued(a)),
            ModuleOperation::new("prepareDashboards", |a: Running| {
                let backend = self.backend(&a.bin, a.pid)?;
                self.panel.prepare(&self.owner.path, &backend, || {
                    self.backend(&a.bin, a.pid).map(|_| ())
                })
            }),
            ModuleOperation::new("openDashboards", |a: Open| {
                let backend = self.backend(&a.bin, a.pid)?;
                self.panel
                    .open(&self.owner.path, &backend, &a.generation, || {
                        self.backend(&a.bin, a.pid).map(|_| ())
                    })
            }),
            ModuleOperation::new("dashboardProgress", |_: Empty| self.panel.progress()),
            ModuleOperation::new("stopDashboards", |_: Empty| self.panel.stop().map(|_| true)),
        ]
    }
}
