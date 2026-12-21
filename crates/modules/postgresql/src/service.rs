use super::{document::Documents, *};
use flyenv_core::{files, service::OwnedService};
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_platform::{
    command::{check_active, isolated_output},
    process::{OwnedProcess, StopSignal},
};
use flyenv_shared::Error;
use std::{
    ffi::OsString,
    fs::{self, File},
    io::{ErrorKind, Read, Seek, SeekFrom},
    net::{IpAddr, Ipv4Addr, Ipv6Addr, TcpListener},
    process::Command,
    sync::{TryLockError, atomic::Ordering},
    thread,
    time::{Duration, Instant},
};

// PostgreSQL supports include files, external tablespaces and executable hooks. This owner exposes
// ordinary tuning settings until those additional paths have their own authorization.
pub(super) struct Network {
    pub port: u16,
    addresses: Vec<IpAddr>,
}

pub(super) struct ActiveProfile {
    directory: PathBuf,
    network: Network,
}

const LOOPBACK: [IpAddr; 2] = [
    IpAddr::V4(Ipv4Addr::LOCALHOST),
    IpAddr::V6(Ipv6Addr::LOCALHOST),
];

pub(super) fn settings(text: &str) -> Result<Network> {
    let mut network = Network {
        port: 5432,
        addresses: LOOPBACK.to_vec(),
    };
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let invalid = || {
            Error::new(
                "config",
                format!(
                    "Invalid or unsupported private PostgreSQL setting on line {}",
                    i + 1
                ),
            )
        };
        let (name, value) = line.split_once('=').ok_or_else(invalid)?;
        let raw = value.split('#').next().unwrap_or_default().trim();
        let v = raw
            .strip_prefix('\'')
            .and_then(|v| v.strip_suffix('\''))
            .unwrap_or(raw);
        if v.is_empty() && name.trim() != "listen_addresses" {
            return Err(invalid());
        }
        match name.trim() {
            "port" => {
                network.port = v
                    .parse::<u16>()
                    .ok()
                    .filter(|p| *p > 0)
                    .ok_or_else(invalid)?;
            }
            "listen_addresses" => {
                network.addresses.clear();
                for address in v.split(',').filter(|_| !v.is_empty()) {
                    match address.trim() {
                        "127.0.0.1" => network.addresses.push(LOOPBACK[0]),
                        "::1" => network.addresses.push(LOOPBACK[1]),
                        "localhost" => network.addresses.extend(LOOPBACK),
                        _ => return Err(invalid()),
                    }
                }
                network.addresses.sort_unstable();
                network.addresses.dedup();
            }
            "max_connections"
            | "shared_buffers"
            | "dynamic_shared_memory_type"
            | "max_wal_size"
            | "min_wal_size"
            | "log_timezone"
            | "timezone"
            | "datestyle"
            | "lc_messages"
            | "lc_monetary"
            | "lc_numeric"
            | "lc_time"
            | "default_text_search_config"
            | "autovacuum_worker_slots"
            | "work_mem"
            | "maintenance_work_mem"
            | "log_min_messages"
            | "statement_timeout"
            | "idle_in_transaction_session_timeout"
            | "log_connections"
            | "log_disconnections"
            | "max_worker_processes"
            | "effective_cache_size" => {
                if !v
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "_., /+-".contains(c))
                {
                    return Err(invalid());
                }
            }
            _ => return Err(invalid()),
        }
    }
    Ok(network)
}

impl Network {
    fn reserve_new_listeners(&self, active: Option<&Self>) -> Result<Vec<TcpListener>> {
        let mut reservations = Vec::new();
        for address in &self.addresses {
            if active.is_some_and(|old| old.port == self.port && old.addresses.contains(address)) {
                continue;
            }
            match TcpListener::bind((*address, self.port)) {
                Ok(listener) => reservations.push(listener),
                // PostgreSQL can use its Unix socket where an IP family is unavailable.
                Err(error)
                    if matches!(
                        error.kind(),
                        ErrorKind::AddrNotAvailable | ErrorKind::Unsupported
                    ) => {}
                Err(error) => {
                    return Err(Error::new(
                        "listen",
                        format!("Cannot bind {address}:{}: {error}", self.port),
                    ));
                }
            }
        }
        Ok(reservations)
    }
}
impl PostgresModule {
    fn observe_runtime(&self) -> Result<(ServiceStatus, bool)> {
        let mut service = lock(&self.service)?;
        let state = service.observe("PostgreSQL")?;
        let needs_retirement = !service.has_child() && lock(&self.active_profile)?.is_some();
        Ok((state, needs_retirement))
    }

    // The lifecycle operation guard prevents retiring a profile that was started
    // after the status observation. Release the process lock before stopping pgAdmin.
    fn status_during_operation(&self) -> Result<ServiceStatus> {
        let (state, needs_retirement) = self.observe_runtime()?;
        if needs_retirement {
            self.panel.available.store(false, Ordering::Release);
            self.panel.stop()?;
            lock(&self.active_profile)?.take();
        }
        Ok(state)
    }

    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        self.request_stop(action)?;
        self.wait_stopped()
    }
    pub(super) fn panel_target(&self) -> Result<super::pgadmin::Target> {
        let mut owner = lock(&self.service)?;
        let state = owner.observe("PostgreSQL")?;
        let pid = state
            .pid
            .filter(|_| state.state == Phase::Running && owner.has_child())
            .ok_or_else(|| Error::new("service", "Start PostgreSQL before opening pgAdmin"))?;
        let profile = lock(&self.active_profile)?;
        let net = &profile
            .as_ref()
            .ok_or_else(|| Error::new("service", "Running PostgreSQL profile unavailable"))?
            .network;
        if !net.addresses.contains(&IpAddr::V4(Ipv4Addr::LOCALHOST)) || net.port == u16::MAX {
            return Err(Error::new(
                "port",
                "pgAdmin needs a PostgreSQL IPv4 loopback port from 1 through 65534",
            ));
        }
        Ok(super::pgadmin::Target {
            generation: state.generation,
            pid,
            port: net.port,
        })
    }
    fn request_stop(&self, action: ServiceAction) -> Result<()> {
        lock(&self.service)?.check_before_stop(action)?;
        self.panel.available.store(false, Ordering::Release);
        self.panel.stop()?;
        lock(&self.service)?.request_stop(|_| {
            Err(Error::new(
                "platform",
                "Unix PostgreSQL supervision required",
            ))
        })
    }
    fn wait_stopped(&self) -> Result<ServiceStatus> {
        let until = Instant::now() + Duration::from_secs(15);
        loop {
            let state = self.status_during_operation()?;
            if state.state != Phase::Stopping {
                return Ok(state);
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "stopping",
                    "Waiting for PostgreSQL to complete fast shutdown",
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
    fn validate(&self, doc: &Documents) -> Result<Network> {
        let cfg = self.config_file(doc, "postgresql.conf")?;
        let network = settings(&cfg.text)?;
        let auto = self.config_file(doc, "postgresql.auto.conf")?;
        if auto
            .text
            .lines()
            .any(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        {
            return Err(Error::new(
                "config",
                "This owned profile does not yet support ALTER SYSTEM overrides",
            ));
        }
        for flag in ["standby.signal", "recovery.signal", "recovery.conf"] {
            if doc.path(flag).try_exists()? {
                return Err(Error::new(
                    "config",
                    "PostgreSQL recovery profiles require separate ownership",
                ));
            }
        }
        self.validate_native(doc, &doc.path("postgresql.conf"), network.port)?;
        Ok(network)
    }
    pub(super) fn validate_native(
        &self,
        doc: &Documents,
        candidate: &Path,
        port: u16,
    ) -> Result<()> {
        let result = isolated_output(
            Command::new(doc.tool("postgres"))
                .arg("-D")
                .arg(&doc.profile.directory)
                .args(["-C", "port"])
                .arg("-c")
                .arg(format!("config_file={}", candidate.display()))
                .env("PATH", "/usr/bin:/bin")
                .env("LC_ALL", "C"),
            Duration::from_secs(5),
            || Ok(()),
        )?;
        if !result.status.success()
            || String::from_utf8_lossy(&result.stdout).trim() != port.to_string()
        {
            return Err(Error::new(
                "config",
                format!(
                    "PostgreSQL rejected this configuration: {}",
                    String::from_utf8_lossy(&result.stderr).trim()
                ),
            ));
        }
        Ok(())
    }
    // pg_ctl status only observes the recorded PID. A live or malformed record stays untouched.
    // postgres performs its own lock/shared-memory checks before replacing a genuinely stale record.
    fn allow_cold_start(&self, doc: &Documents) -> Result<()> {
        let path = doc.path("postmaster.pid");
        if !path.try_exists()? && !path.is_symlink() {
            return Ok(());
        }
        files::checked_private_file(&path, &doc.profile.directory)?;
        let record = fs::read_to_string(&path)?;
        let mut lines = record.lines();
        if !lines
            .next()
            .and_then(|p| p.parse::<i32>().ok())
            .is_some_and(|p| p > 1)
            || lines.next() != doc.profile.directory.to_str()
        {
            return Err(Error::new(
                "ownership",
                "The PostgreSQL PID record does not identify this data directory",
            ));
        }
        let state = isolated_output(
            Command::new(doc.tool("pg_ctl"))
                .args(["status", "-D"])
                .arg(&doc.profile.directory)
                .env("LC_ALL", "C"),
            Duration::from_secs(3),
            || Ok(()),
        )?;
        if state.status.code() == Some(3) && fs::read_to_string(&path)? == record {
            return Ok(());
        }
        Err(Error::new(
            "inUse",
            "An active or unverified PostgreSQL instance already owns this profile",
        ))
    }
    fn runtime(&self, action: ServiceAction, bin: &Path, expected: &str) -> Result<()> {
        let guard = lock(&self.files)?;
        let doc = if action == ServiceAction::StartVersion {
            self.documents(bin)?
        } else {
            self.selected(Some(bin))?
        };
        if doc.target.kind != expected {
            return Err(Error::new("superseded", "PostgreSQL profile changed"));
        }
        self.prepare(&doc)?;
        self.validate_tree(&doc)?;
        self.allow_cold_start(&doc)?;
        let network = self.validate(&doc)?;
        let port = network.port;
        let private = self.sockets.path();
        let receipt = private.join("child.pid");
        if receipt.try_exists()? {
            fs::remove_file(&receipt)?;
        }
        let hba = private.join("pg_hba.conf");
        if hba.try_exists()? || hba.is_symlink() {
            files::checked_private_file(
                &private.canonicalize()?.join("pg_hba.conf"),
                &private.canonicalize()?,
            )?;
        }
        fs::write(
            &hba,
            "local all all trust\nhost all all 127.0.0.1/32 scram-sha-256\nhost all all ::1/128 scram-sha-256\n",
        )?;
        let args: Vec<OsString> = vec![
            "-D".into(),
            doc.profile.directory.as_os_str().into(),
            "-k".into(),
            private.as_os_str().into(),
            "-p".into(),
            port.to_string().into(),
            "-c".into(),
            format!("hba_file={}", hba.display()).into(),
            "-c".into(),
            "logging_collector=off".into(),
        ];
        let log = doc.path("pg.log");
        let out = if log.try_exists()? || log.is_symlink() {
            files::append_log_handle(&log, &doc.profile.directory)?
        } else {
            File::options().create_new(true).append(true).open(&log)?
        };
        let offset = out.metadata()?.len();
        {
            let mut service = lock(&self.service)?;
            service.require_intent(action)?;
            service.starting(bin);
            service.attach(OwnedProcess::start_with_config(
                &doc.tool("postgres"),
                &args,
                &doc.profile.directory,
                out,
                StopSignal::Interrupt,
                None,
                Some(&receipt),
            )?);
            *lock(&self.active_profile)? = Some(ActiveProfile {
                directory: doc.profile.directory.clone(),
                network,
            });
        }
        drop(guard);
        let until = Instant::now() + Duration::from_secs(15);
        loop {
            check_active()?;
            if self.status_during_operation()?.state == Phase::Error {
                let mut reader = File::open(&log)?;
                let size = reader.metadata()?.len();
                reader.seek(SeekFrom::Start(offset.max(size.saturating_sub(8192))))?;
                let mut bytes = vec![];
                reader.take(8192).read_to_end(&mut bytes)?;
                let text = String::from_utf8_lossy(&bytes);
                let detail = text
                    .lines()
                    .rev()
                    .find(|l| l.contains("FATAL:"))
                    .unwrap_or("See the PostgreSQL profile log");
                return Err(Error::new("service", detail));
            }
            if let (Ok(received), Ok(record)) = (
                fs::read_to_string(&receipt),
                fs::read_to_string(doc.path("postmaster.pid")),
            ) {
                let mut lines = record.lines();
                let pid = lines.next().and_then(|v| v.parse::<u32>().ok());
                if let Some(pid) =
                    pid.filter(|p| *p > 1 && received.trim().parse::<u32>() == Ok(*p))
                    && lines.next() == doc.profile.directory.to_str()
                    && lines.last().is_some_and(|v| v.trim() == "ready")
                {
                    let out = isolated_output(
                        Command::new(doc.tool("psql"))
                            .args(["-XAtw", "-U", "root", "-d", "postgres", "-h"])
                            .arg(private)
                            .arg("-p")
                            .arg(port.to_string())
                            .args(["-c", "SHOW server_version", "-c", "SHOW data_directory"])
                            .env("PGCONNECT_TIMEOUT", "2")
                            .env("LC_ALL", "C"),
                        Duration::from_secs(3),
                        || Ok(()),
                    )?;
                    let answer = String::from_utf8_lossy(&out.stdout);
                    if out.status.success()
                        && answer.trim_end_matches('\n').split_once('\n').is_some_and(
                            |(version, directory)| {
                                version.split_whitespace().next() == Some(doc.version.as_str())
                                    && Path::new(directory) == doc.profile.directory
                            },
                        )
                    {
                        lock(&self.service)?.ready(pid);
                        self.panel.available.store(true, Ordering::Release);
                        return Ok(());
                    }
                }
            }
            if Instant::now() >= until {
                return Err(Error::new("timeout", "PostgreSQL SQL readiness timed out"));
            }
            thread::sleep(Duration::from_millis(45));
        }
    }
}
impl ServiceProvider for PostgresModule {
    fn database_endpoint(
        &self,
        expected: &ServiceStatus,
    ) -> Result<Option<flyenv_module_api::module::LocalDatabaseEndpoint>> {
        let mut owner = lock(&self.service)?;
        let state = owner.observe("PostgreSQL")?;
        if state.state != Phase::Running
            || state.generation != expected.generation
            || state.bin != expected.bin
            || state.pid != expected.pid
            || !owner.has_child()
        {
            return Err(Error::new("superseded", "PostgreSQL instance changed"));
        }
        let profile = lock(&self.active_profile)?;
        let active = profile
            .as_ref()
            .ok_or_else(|| Error::new("service", "PostgreSQL profile unavailable"))?;
        Ok(Some(flyenv_module_api::module::LocalDatabaseEndpoint {
            port: active.network.port,
            socket_directory: self.sockets.path().into(),
            user: "root",
        }))
    }

    fn status(&self) -> Result<ServiceStatus> {
        let (state, needs_retirement) = self.observe_runtime()?;
        if !needs_retirement {
            return Ok(state);
        }
        match self.operation.try_lock() {
            Ok(_operation) => self.status_during_operation(),
            Err(TryLockError::WouldBlock) => Ok(state),
            Err(TryLockError::Poisoned(_)) => {
                Err(Error::new("internal", "PostgreSQL operation lock poisoned"))
            }
        }
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let owner = &self.service;
        let _op = OwnedService::operation(owner, &self.operation, action, bin)?;
        let state = self.status_during_operation()?;
        let active = lock(owner)?.has_child();
        if action == ServiceAction::Stop {
            if active && bin.is_some_and(|p| state.bin.as_deref() != Some(p)) {
                return Err(Error::new(
                    "superseded",
                    "A different PostgreSQL installation is running",
                ));
            }
            return self.stop(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Choose an installed pg_ctl"))?;
        let (target, reservations) = {
            let _files = lock(&self.files)?;
            let doc = if action == ServiceAction::StartVersion {
                self.documents(bin)?
            } else {
                self.selected(Some(bin))?
            };
            let mut reservations = Vec::new();
            if active {
                if state.bin.as_deref() == Some(bin)
                    && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
                {
                    return Ok(state);
                }
                if state.bin.as_deref() != Some(bin)
                    && matches!(
                        action,
                        ServiceAction::Restart | ServiceAction::RestartSaved { .. }
                    )
                {
                    return Err(Error::new(
                        "superseded",
                        "A different PostgreSQL installation is running",
                    ));
                }
                self.prepare(&doc)?;
                if !lock(&self.active_profile)?
                    .as_ref()
                    .is_some_and(|old| old.directory == doc.profile.directory)
                {
                    self.validate_tree(&doc)?;
                    self.allow_cold_start(&doc)?;
                }
                let network = self.validate(&doc)?;
                reservations = network.reserve_new_listeners(
                    lock(&self.active_profile)?.as_ref().map(|old| &old.network),
                )?;
                // Keep the selected profile stable through the actual stop request.
                self.request_stop(action)?;
            }
            (doc.target.kind, reservations)
        };
        if active {
            self.wait_stopped()?;
        }
        drop(reservations);
        if let Err(e) = self.runtime(action, bin, &target) {
            if lock(owner)?.has_child() {
                self.stop(ServiceAction::Stop)?;
            }
            if e.code != "superseded" {
                lock(owner)?.failed(e.message.clone());
            }
            return Err(e);
        }
        self.status_during_operation()
    }
}
impl CheckProvider for PostgresModule {
    fn check(&self, bin: &Path) -> Result<String> {
        let _files = lock(&self.files)?;
        let doc = self.selected(Some(bin))?;
        let port = self.validate(&doc)?.port;
        Ok(format!(
            "PostgreSQL {} · port {port} · {}",
            doc.target.major,
            doc.profile.directory.display()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ActiveProfile, Phase, PostgresModule, ServiceProvider, VersionCache, lock, settings,
    };
    use std::sync::{Arc, atomic::Ordering};

    #[test]
    fn status_leaves_retirement_to_the_in_flight_service_operation() {
        let root = tempfile::tempdir().unwrap();
        let module = PostgresModule::new(
            root.path(),
            Arc::new(VersionCache::new(root.path().to_owned())),
            Default::default(),
        )
        .unwrap();
        let operation = module.operation.lock().unwrap();
        // The operation observed an exited child and still owns the old profile's retirement.
        *lock(&module.active_profile).unwrap() = Some(ActiveProfile {
            directory: root.path().join("old-profile"),
            network: settings("listen_addresses = '127.0.0.1'\nport = 15432").unwrap(),
        });
        module.panel.available.store(true, Ordering::Release);
        assert_eq!(module.status().unwrap().state, Phase::Stopped);
        assert!(lock(&module.active_profile).unwrap().is_some());
        assert!(module.panel.available.load(Ordering::Acquire));
        drop(operation);

        assert_eq!(module.status().unwrap().state, Phase::Stopped);
        assert!(lock(&module.active_profile).unwrap().is_none());
        assert!(!module.panel.available.load(Ordering::Acquire));
    }

    #[test]
    fn private_tuning_allows_loopback_and_rejects_unowned_configuration() {
        let network = settings("listen_addresses = 'localhost, ::1'\nport = 12345 # selected port\nshared_buffers = 128MB").unwrap();
        assert_eq!(network.port, 12345);
        assert_eq!(network.addresses, super::LOOPBACK);
        assert!(
            settings("listen_addresses = ''")
                .unwrap()
                .addresses
                .is_empty()
        );
        for text in [
            "port = 0",
            "listen_addresses = '*'",
            "include = 'another.conf'",
            "data_directory = '/other'",
            "logging_collector = on",
            "shared_buffers = '128MB",
        ] {
            assert!(settings(text).is_err(), "{text}");
        }
    }
}
