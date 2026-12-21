use super::{MongoModule, document::prepare_data};
use flyenv_core::{files, service::OwnedService};
use flyenv_module_api::{
    module::{CheckProvider, ServiceProvider},
    service::{Phase, ServiceAction, ServiceStatus},
};
use flyenv_platform::process::OwnedProcess;
use flyenv_shared::{Error, Result, lock};
use std::{
    fs::{self, File},
    net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener},
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

pub(super) struct Runtime {
    private: tempfile::TempDir,
    listeners: Vec<SocketAddr>,
    data: PathBuf,
    pidfile: PathBuf,
}

fn listeners(addresses: &str, port: u16) -> Vec<SocketAddr> {
    // The document validator only admits these two literal addresses.
    let mut result = addresses
        .split(',')
        .map(|address| match address.trim() {
            "::1" => SocketAddr::from((Ipv6Addr::LOCALHOST, port)),
            _ => SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
        })
        .collect::<Vec<_>>();
    result.sort_unstable();
    result.dedup();
    result
}

fn pid(path: &Path) -> Option<u32> {
    let text = fs::read_to_string(path).ok()?;
    text.trim().parse::<u32>().ok().filter(|pid| *pid > 1)
}

impl MongoModule {
    fn clean_stopped(&self) -> Result<()> {
        let mut runtime = lock(&self.runtime)?;
        if let Some(proof) = runtime.as_ref() {
            if proof.pidfile.try_exists()? || proof.pidfile.is_symlink() {
                files::checked_private_file(&proof.pidfile, &self.owner.path)?;
                let actual = pid(&proof.pidfile);
                if actual.is_none() || actual != pid(&proof.private.path().join("child.pid")) {
                    return Err(Error::new("ownership", "MongoDB PID record changed"));
                }
                fs::remove_file(&proof.pidfile)?;
            }
            runtime.take();
        }
        Ok(())
    }
    fn clean_observed_stop(&self, generation: u64) -> Result<ServiceStatus> {
        // start_process holds this lock through installation of both the child and its runtime.
        // Panel operations may ask for service state while a stop waits, so drop the service
        // mutex before waiting on the panel.
        let _files = lock(&self.files)?;
        let mut service = lock(&self.service)?;
        let state = service.observe("MongoDB")?;
        if service.has_child() || state.generation != generation {
            return Ok(state);
        }
        drop(service);
        self.clean_stopped()?;
        if self.dbgate.in_use() {
            self.dbgate.stop()?;
        }
        Ok(state)
    }
    pub(super) fn stop_process(&self, action: ServiceAction) -> Result<ServiceStatus> {
        self.stop_bound(action, None)
    }

    fn stop_bound(
        &self,
        action: ServiceAction,
        expected: Option<(&Path, &str)>,
    ) -> Result<ServiceStatus> {
        {
            let _files = lock(&self.files)?;
            if let Some((bin, target)) = expected {
                let doc = if action == ServiceAction::StartVersion {
                    self.documents_for(bin.to_owned(), Some(target))?
                } else {
                    self.documents(Some(target))?
                };
                if matches!(action, ServiceAction::Start | ServiceAction::StartVersion) {
                    self.prepare(&doc)?;
                }
                let options =
                    doc.options(&files::read_config(&doc.config, &self.owner.path)?.text)?;
                let runtime = lock(&self.runtime)?;
                if let Some(old) = runtime.as_ref() {
                    files::checked_private_file(&old.pidfile, &self.owner.path)?;
                    let actual = pid(&old.pidfile);
                    if actual.is_none() || actual != pid(&old.private.path().join("child.pid")) {
                        return Err(Error::new("ownership", "MongoDB PID record changed"));
                    }
                    super::document::check_data_owner(&self.owner.path, &old.data)?;
                    if doc.data != old.data && (doc.data.try_exists()? || doc.data.is_symlink()) {
                        prepare_data(&self.owner.path, &doc.data)?;
                    }
                    if doc.log.try_exists()? || doc.log.is_symlink() {
                        files::checked_private_file(&doc.log, &self.owner.path)?;
                    }
                    let addresses = options.net.bind_ip.as_deref().unwrap_or("127.0.0.1");
                    for listener in listeners(addresses, options.net.port.unwrap_or(27017)) {
                        if !old.listeners.contains(&listener) {
                            drop(TcpListener::bind(listener)?);
                        }
                    }
                }
                flyenv_platform::command::check_active()?;
            }
            lock(&self.service)?.check_before_stop(action)?;
            self.dbgate.stop()?;
            let mut owner = lock(&self.service)?;
            owner.request_stop(|_| {
                Err(Error::new(
                    "platform",
                    "MongoDB shutdown requires Unix supervision",
                ))
            })?;
        }
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            let s = self.status()?;
            if s.state != Phase::Stopping {
                return Ok(s);
            }
            if Instant::now() >= deadline {
                return Err(Error::new("stopping", "Waiting for MongoDB shutdown"));
            }
            thread::sleep(Duration::from_millis(35));
        }
    }
    #[cfg(unix)]
    fn start_process(&self, action: ServiceAction, bin: &Path, expected: &str) -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let files_guard = lock(&self.files)?;
        let doc = if action == ServiceAction::StartVersion {
            self.documents_for(bin.to_owned(), Some(expected))?
        } else {
            self.documents(Some(expected))?
        };
        if doc.bin != bin {
            return Err(Error::new("selection", "MongoDB selection changed"));
        }
        self.prepare(&doc)?;
        let options = doc.options(&files::read_config(&doc.config, &self.owner.path)?.text)?;
        let port = options.net.port.unwrap_or(27017);
        let configured = options.net.bind_ip.as_deref().unwrap_or("127.0.0.1");
        let listeners = listeners(configured, port);
        for listener in &listeners {
            drop(TcpListener::bind(listener)?);
        }
        let pidfile = self.owner.path.join("mongodb.pid");
        if pidfile.try_exists()? || pidfile.is_symlink() {
            return Err(Error::new("inUse", "MongoDB PID record already exists"));
        }
        if doc.log.try_exists()? || doc.log.is_symlink() {
            files::checked_private_file(&doc.log, &self.owner.path)?;
        }
        prepare_data(&self.owner.path, &doc.data)?;
        let private = tempfile::Builder::new()
            .prefix("flyenv-m-")
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in("/tmp")?;
        let receipt = private.path().join("child.pid");
        let socket = private.path().join(format!("mongodb-{port}.sock"));
        let effective = private.path().join("runtime.conf");
        let bind_ip = listeners
            .iter()
            .map(|addr| addr.ip().to_string())
            .collect::<Vec<_>>()
            .join(",");
        let yaml = options.runtime(bind_ip, port)?;
        fs::write(&effective, yaml)?;
        let args = vec![
            "--config".into(),
            effective.into_os_string(),
            "--logpath".into(),
            doc.log.as_os_str().into(),
            "--pidfilepath".into(),
            pidfile.as_os_str().into(),
            "--unixSocketPrefix".into(),
            private.path().as_os_str().into(),
        ];
        let stderr = File::options().create(true).append(true).open(&doc.log)?;
        {
            let mut service = lock(&self.service)?;
            service.require_intent(action)?;
            service.starting(bin);
            // A database checkpoint may take longer than a project command's TERM grace.
            // The foreground supervisor sends TERM to this exact child and waits for exit.
            let child = OwnedProcess::start_with_config(
                bin,
                &args,
                &self.owner.path,
                stderr,
                flyenv_platform::process::StopSignal::Term,
                None,
                Some(&receipt),
            )?;
            service.attach(child);
            *lock(&self.runtime)? = Some(Runtime {
                private,
                listeners,
                data: doc.data,
                pidfile: pidfile.clone(),
            });
        }
        drop(files_guard);
        let deadline = Instant::now() + Duration::from_secs(12);
        loop {
            flyenv_platform::command::check_active()?;
            if self.status()?.state == Phase::Error {
                return Err(Error::new(
                    "service",
                    "MongoDB exited before readiness; see its log",
                ));
            }
            if let Some(actual) = pid(&receipt)
                && pid(&pidfile) == Some(actual)
                && super::protocol::ping(&socket, actual).unwrap_or(false)
            {
                lock(&self.service)?.ready(actual);
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(Error::new(
                    "timeout",
                    "MongoDB protocol readiness timed out",
                ));
            }
            thread::sleep(Duration::from_millis(35));
        }
    }
    #[cfg(not(unix))]
    fn start_process(&self, _: ServiceAction, _: &Path, _: &str) -> Result<()> {
        Err(Error::new(
            "platform",
            "MongoDB supervisor is unavailable on this platform",
        ))
    }
}

impl ServiceProvider for MongoModule {
    fn database_tcp_endpoint(&self, expected: &ServiceStatus) -> Result<Option<SocketAddr>> {
        let mut owner = lock(&self.service)?;
        let state = owner.observe("MongoDB")?;
        if state.state != Phase::Running
            || state.generation != expected.generation
            || state.bin != expected.bin
            || state.pid != expected.pid
            || !owner.has_child()
        {
            return Err(Error::new("superseded", "MongoDB instance changed"));
        }
        let runtime = lock(&self.runtime)?;
        let active = runtime
            .as_ref()
            .ok_or_else(|| Error::new("service", "MongoDB endpoint unavailable"))?;
        Ok(active.listeners.first().copied())
    }

    fn status(&self) -> Result<ServiceStatus> {
        let (state, stopped) = {
            let mut service = lock(&self.service)?;
            let state = service.observe("MongoDB")?;
            (state, !service.has_child())
        };
        if stopped {
            return self.clean_observed_stop(state.generation);
        }
        Ok(state)
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _op = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop_process(action);
        }
        let bin = bin.ok_or_else(|| Error::new("argument", "Expected MongoDB executable"))?;
        let target = if action == ServiceAction::StartVersion {
            let _files = lock(&self.files)?;
            self.documents_for(bin.to_owned(), None)?.target
        } else {
            self.document_target(Some(bin))?
        };
        let state = self.status()?;
        if matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
            && state.state == Phase::Running
        {
            if state.bin.as_deref() == Some(bin) {
                return Ok(state);
            }
            self.stop_bound(action, Some((bin, &target.kind)))?;
        } else if matches!(
            action,
            ServiceAction::Restart | ServiceAction::RestartSaved { .. }
        ) {
            if matches!(
                state.state,
                Phase::Running | Phase::Starting | Phase::Stopping
            ) && state.bin.as_deref() != Some(bin)
            {
                return Err(Error::new(
                    "inUse",
                    "Stop the running MongoDB installation before switching",
                ));
            }
            self.stop_bound(action, Some((bin, &target.kind)))?;
        }
        if lock(&self.service)?.has_child() {
            return Err(Error::new("running", "MongoDB is already running"));
        }
        if let Err(error) = self.start_process(action, bin, &target.kind) {
            if lock(&self.service)?.has_child() {
                self.stop_process(ServiceAction::Stop)?;
            }
            if error.code != "superseded" {
                lock(&self.service)?.failed(error.message.clone());
            }
            return Err(error);
        }
        self.status()
    }
}
impl CheckProvider for MongoModule {
    fn check(&self, bin: &Path) -> Result<String> {
        let _files = lock(&self.files)?;
        let doc = self.documents(None)?;
        if doc.bin != bin {
            return Err(Error::new(
                "selection",
                "Select the verified MongoDB executable",
            ));
        }
        self.prepare(&doc)?;
        let cfg = doc.options(&files::read_config(&doc.config, &self.owner.path)?.text)?;
        Ok(format!(
            "MongoDB {} · {}:{}",
            doc.target.series,
            cfg.net.bind_ip.as_deref().unwrap_or("127.0.0.1"),
            cfg.net.port.unwrap_or(27017)
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_late_stopped_observation_cannot_remove_the_new_runtime() {
        let data = tempfile::tempdir().unwrap();
        let mongo = MongoModule::new(
            data.path(),
            std::sync::Arc::new(flyenv_platform::version_cache::VersionCache::new(
                data.path().into(),
            )),
            Default::default(),
        )
        .unwrap();
        let prior = mongo.status().unwrap().generation;
        let private = tempfile::tempdir().unwrap();
        let path = private.path().to_owned();
        fs::write(path.join("child.pid"), "54321").unwrap();
        let marker = mongo.owner.path.join("mongodb.pid");
        fs::write(&marker, "54321").unwrap();
        lock(&mongo.service)
            .unwrap()
            .starting(Path::new("new-generation"));
        *lock(&mongo.runtime).unwrap() = Some(Runtime {
            private,
            pidfile: marker.clone(),
            listeners: listeners("127.0.0.1", 27017),
            data: path.join("data"),
        });
        assert_ne!(mongo.clean_observed_stop(prior).unwrap().generation, prior);
        assert!(path.is_dir() && marker.exists());
        assert!(lock(&mongo.runtime).unwrap().is_some());
    }
}
