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
    io::{Read, Seek, SeekFrom},
    process::Command,
    thread,
    time::{Duration, Instant},
};

// PostgreSQL supports include files, external tablespaces and executable hooks. This owner exposes
// ordinary tuning settings until those additional paths have their own authorization.
pub(super) fn settings(text: &str) -> Result<u16> {
    let mut port = 5432;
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
                port = v
                    .parse::<u16>()
                    .ok()
                    .filter(|p| *p > 0)
                    .ok_or_else(invalid)?;
            }
            "listen_addresses" => {
                if !v.is_empty()
                    && !v
                        .split(',')
                        .all(|a| matches!(a.trim(), "127.0.0.1" | "::1" | "localhost"))
                {
                    return Err(invalid());
                }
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
    Ok(port)
}
impl PostgresModule {
    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        self.request_stop(action)?;
        self.wait_stopped()
    }
    fn request_stop(&self, action: ServiceAction) -> Result<()> {
        let mut owner = lock(&self.service)?;
        owner.check_before_stop(action)?;
        owner.request_stop(|_| {
            Err(Error::new(
                "platform",
                "Unix PostgreSQL supervision required",
            ))
        })
    }
    fn wait_stopped(&self) -> Result<ServiceStatus> {
        let until = Instant::now() + Duration::from_secs(15);
        loop {
            let state = self.status()?;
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
    fn validate(&self, doc: &Documents) -> Result<u16> {
        let cfg = self.config_file(doc, "postgresql.conf")?;
        let port = settings(&cfg.text)?;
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
        self.validate_native(doc, &doc.path("postgresql.conf"), port)?;
        Ok(port)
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
        files::checked_private_file(&path, &self.owner.path)?;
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
        let port = self.validate(&doc)?;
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
        if log.try_exists()? || log.is_symlink() {
            files::checked_private_file(&log, &self.owner.path)?;
        }
        let out = File::options().create(true).append(true).open(&log)?;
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
            *lock(&self.active_data)? = Some(doc.profile.directory.clone());
        }
        drop(guard);
        let until = Instant::now() + Duration::from_secs(15);
        loop {
            check_active()?;
            if self.status()?.state == Phase::Error {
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
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let state = owner.observe("PostgreSQL")?;
        if !owner.has_child() {
            lock(&self.active_data)?.take();
        }
        Ok(state)
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let owner = &self.service;
        let _op = OwnedService::operation(owner, &self.operation, action, bin)?;
        let state = self.status()?;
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
        let target = {
            let _files = lock(&self.files)?;
            let doc = if action == ServiceAction::StartVersion {
                self.documents(bin)?
            } else {
                self.selected(Some(bin))?
            };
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
                if lock(&self.active_data)?.as_deref() != Some(doc.profile.directory.as_path()) {
                    self.validate_tree(&doc)?;
                    self.allow_cold_start(&doc)?;
                }
                self.validate(&doc)?;
                // Keep the selected profile stable through the actual stop request.
                self.request_stop(action)?;
            }
            doc.target.kind
        };
        if active {
            self.wait_stopped()?;
        }
        if let Err(e) = self.runtime(action, bin, &target) {
            if lock(owner)?.has_child() {
                self.stop(ServiceAction::Stop)?;
            }
            if e.code != "superseded" {
                lock(owner)?.failed(e.message.clone());
            }
            return Err(e);
        }
        self.status()
    }
}
impl CheckProvider for PostgresModule {
    fn check(&self, bin: &Path) -> Result<String> {
        let _files = lock(&self.files)?;
        let doc = self.selected(Some(bin))?;
        let port = self.validate(&doc)?;
        Ok(format!(
            "PostgreSQL {} · port {port} · {}",
            doc.target.major,
            doc.profile.directory.display()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::settings;
    #[test]
    fn private_tuning_allows_loopback_and_rejects_unowned_configuration() {
        assert_eq!(settings("listen_addresses = 'localhost, ::1'\nport = 12345 # selected port\nshared_buffers = 128MB").unwrap(),12345);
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
