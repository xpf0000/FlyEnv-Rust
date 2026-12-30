use super::*;
use flyenv_core::web_panel::owned_connection;
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_platform::{command::check_active, process::OwnedProcess};
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener},
    process::Command,
    thread,
    time::{Duration, Instant},
};

// Index.vue uses the first line containing http_addr, even a comment.
// Only a numeric port still owned by the running version may be opened.
fn web_port(text: &str) -> Option<u16> {
    let Some(line) = text.lines().find(|line| line.contains("http_addr")) else {
        return Some(7700);
    };
    line.trim()
        .rsplit('=')
        .next()?
        .rsplit(':')
        .next()?
        .replacen('"', "", 1)
        .parse::<u16>()
        .ok()
        .filter(|port| *port != 0)
}

#[derive(Clone, Copy)]
enum DirectorySource {
    Desktop,
    ForkDefault,
}

pub(super) struct Plan {
    source: DirectorySource,
    bin: PathBuf,
    settings: settings::Settings,
    version: String,
    cwd: PathBuf,
    config: PathBuf,
    revision: String,
    work: tempfile::TempDir,
}
// A certificate-protected endpoint may require the user's client key.
// Match the actual executable of the supervised listener instead of
// borrowing a service credential or sending a plaintext health request.
#[cfg(target_os = "macos")]
fn listener_executable(pid: u32) -> Result<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    let mut buffer = [0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: proc_pidpath receives a writable buffer of the declared length.
    let count = unsafe {
        libc::proc_pidpath(
            pid as libc::pid_t,
            buffer.as_mut_ptr().cast(),
            buffer.len() as u32,
        )
    };
    if count <= 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    let path = std::ffi::OsStr::from_bytes(&buffer[..count as usize]);
    Ok(Path::new(path).canonicalize()?)
}

#[cfg(not(target_os = "macos"))]
fn listener_executable(pid: u32) -> Result<PathBuf> {
    Ok(fs::canonicalize(format!("/proc/{pid}/exe"))?)
}

impl Plan {
    fn ready(&self, pid: u32) -> Result<()> {
        if self.settings.tls {
            flyenv_core::web_panel::require_ipv4_listener(pid, self.settings.port)?;
            if listener_executable(pid)? != self.bin {
                return Err(Error::new(
                    "ownership",
                    "Meilisearch listener executable changed",
                ));
            }
            return Ok(());
        }
        let mut http = owned_connection(pid, self.settings.port)?;
        http.write_all(b"GET /version HTTP/1.0\r\nHost: 127.0.0.1\r\nConnection: close\r\n")?;
        if let Some(key) = &self.settings.key {
            write!(http, "Authorization: Bearer {key}\r\n")?;
        }
        http.write_all(b"\r\n")?;
        let mut response = String::new();
        http.take(16 * 1024).read_to_string(&mut response)?;
        if let Some((head, body)) = response.split_once("\r\n\r\n")
            && head
                .lines()
                .next()
                .and_then(|line| line.split_whitespace().nth(1))
                == Some("200")
            && serde_json::from_str::<serde_json::Value>(body)
                .ok()
                .and_then(|value| value["pkgVersion"].as_str().map(str::to_owned))
                .as_ref()
                == Some(&self.version)
        {
            return Ok(());
        }
        Err(Error::new(
            "ready",
            "Meilisearch has not confirmed its version and authentication",
        ))
    }
}
impl MeilisearchModule {
    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut service = lock(&self.service)?;
            service.check_before_stop(action)?;
            if !service.begin_interrupt_stop()? {
                service.request_stop(|_| {
                    Err(Error::new(
                        "platform",
                        "Meilisearch requires Unix supervision",
                    ))
                })?;
            }
        }
        let until = Instant::now() + Duration::from_secs(10);
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            if Instant::now() >= until {
                return Err(
                    lock(&self.service)?.stop_timeout("Waiting for the Meilisearch server to exit")
                );
            }
            thread::sleep(Duration::from_millis(35));
        }
    }
    pub(super) fn web_url(&self) -> Result<Option<String>> {
        let _guard = lock(&self.operation)?;
        let state = self.status()?;
        let Some(pid) = state.pid.filter(|_| state.state == Phase::Running) else {
            return Ok(None);
        };
        if !lock(&self.service)?.owns_group_member(pid) {
            return Err(Error::new(
                "ownership",
                "Meilisearch process ownership changed",
            ));
        }
        let plan = lock(&self.runtime)?;
        let plan = plan
            .as_ref()
            .ok_or_else(|| Error::new("ownership", "Meilisearch runtime is missing"))?;
        if !plan.config.try_exists()? {
            return Ok(None);
        }
        let file =
            flyenv_core::user_config::read_server_config(&self.owner.path, "meilisearch.toml")?;
        if file.path != plan.config || web_port(&file.text) != Some(plan.settings.port) {
            return Ok(None);
        }
        plan.ready(pid)?;
        let scheme = if plan.settings.tls { "https" } else { "http" };
        Ok(Some(format!(
            "{scheme}://127.0.0.1:{}/",
            plan.settings.port
        )))
    }
    fn start(&self, plan: Arc<Plan>, action: &mut ServiceAction) -> Result<ServiceStatus> {
        self.verified_version(&plan.bin)?;
        if self.start_directory(&plan.bin, &plan.version, plan.source)? != plan.cwd {
            return Err(Error::new(
                "ownership",
                "Meilisearch working directory changed",
            ));
        }
        plan.settings.check_paths(&plan.cwd, &plan.version)?;
        let home = self.owner.create_subdirectory(Path::new("home"))?;
        let work = plan.work.path();
        let receipt = work.join("launched.pid");
        if receipt.try_exists()? {
            fs::remove_file(&receipt)?;
        }
        let mut cmd = Command::new(&plan.bin);
        cmd.env_clear()
            .current_dir(&plan.cwd)
            .env("HOME", home)
            .env("TMPDIR", work)
            .env("PATH", "/usr/bin:/bin")
            .env("MEILI_NO_ANALYTICS", "true")
            .arg("--config-file-path")
            .arg(work.join("meilisearch.toml"));
        let root = self.files_root()?;
        let (capture, stdout, stderr) = output::Capture::open(
            &root,
            &Self::log_name(&root, &plan.version, "out"),
            &Self::log_name(&root, &plan.version, "error"),
            output::Filter {
                secrets: plan.settings.key.clone().into_iter().collect(),
                fields: &["--master-key", "master_key", "authorization:", "bearer "],
                omission: b"[Meilisearch diagnostic omitted]\n",
            },
        )?;
        {
            let mut service = lock(&self.service)?;
            service.require_intent(*action)?;
            check_active()?;
            let child = OwnedProcess::start_group(cmd, stdout, stderr, &receipt)?;
            service.starting(&plan.bin);
            if let ServiceAction::RestartSaved { generation } = action {
                *generation = service.observe("Meilisearch")?.generation;
            }
            service.attach(child);
            *lock(&self.runtime)? = Some(plan.clone());
            *lock(&self.output)? = Some(capture);
        }
        // ServiceStart keeps early exits in the current launch attempt for two
        // seconds, including a process that briefly opens a listening socket.
        let launched = Instant::now();
        let until = launched + Duration::from_secs(8);
        loop {
            check_active()?;
            lock(&self.service)?.require_intent(*action)?;
            let status = self.status()?;
            if status.state != Phase::Starting {
                return Err(Error::new(
                    "start",
                    status
                        .error
                        .unwrap_or_else(|| "Meilisearch exited during startup; see its log".into()),
                ));
            }
            if launched.elapsed() >= Duration::from_secs(2)
                && let Ok(raw) = fs::read_to_string(&receipt)
                && let Ok(pid) = raw.trim().parse::<u32>()
                && pid > 1
                && lock(&self.service)?.owns_group_member(pid)
                && plan.ready(pid).is_ok()
            {
                let mut owner = lock(&self.service)?;
                owner.require_intent(*action)?;
                if owner.observe("Meilisearch")?.state == Phase::Starting {
                    owner.ready(pid);
                    return Ok(owner.observe("Meilisearch")?);
                }
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "ready",
                    "Meilisearch did not confirm its local listener",
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
}
impl CheckProvider for MeilisearchModule {
    fn check(&self, bin: &Path) -> Result<String> {
        let _file = lock(&self.files)?;
        let version = self.verified_version(bin)?;
        let doc = settings::document(&self.file("meilisearch.toml")?.text)?;
        let cwd = self.directory_for(bin, &version, DirectoryUse::Access)?;
        let parsed = settings::Settings::parse_in(&doc, Some(&cwd))?;
        parsed.check_paths(&cwd, &version)?;
        let scheme = if parsed.tls { "https" } else { "http" };
        Ok(format!(
            "Meilisearch {version} · {scheme}://127.0.0.1:{}/",
            parsed.port
        ))
    }
}
impl ServiceProvider for MeilisearchModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let state = owner.observe("Meilisearch")?;
        if !owner.has_child() {
            lock(&self.runtime)?.take();
            if let Some(capture) = lock(&self.output)?.take() {
                capture.finish()?;
            }
        } else if state.state != Phase::Stopping
            && let Some(capture) = lock(&self.output)?.as_ref()
        {
            capture.check()?;
        }
        Ok(state)
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        self.control_with_directory(action, bin, DirectorySource::Desktop)
    }
    fn start_from_mcp(&self, bin: &Path) -> Result<ServiceStatus> {
        self.control_with_directory(
            ServiceAction::StartVersion,
            Some(bin),
            DirectorySource::ForkDefault,
        )
    }
}

impl MeilisearchModule {
    fn start_directory(
        &self,
        bin: &Path,
        version: &str,
        source: DirectorySource,
    ) -> Result<PathBuf> {
        // The fork prepares the default before considering any UI override.
        let default = self.working_dir(version)?;
        match source {
            DirectorySource::Desktop => self.directory_for(bin, version, DirectoryUse::Access),
            DirectorySource::ForkDefault => Ok(default),
        }
    }

    fn control_with_directory(
        &self,
        action: ServiceAction,
        bin: Option<&Path>,
        source: DirectorySource,
    ) -> Result<ServiceStatus> {
        let _op = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed Meilisearch"))?;
        let old = self.status()?;
        let active = lock(&self.service)?.has_child();
        let _file = lock(&self.files)?;
        let switching = active && old.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new(
                "inUse",
                "A different Meilisearch version is running",
            ));
        }
        if !switching
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "Meilisearch selection changed"));
        }
        self.verified_version(bin)?;
        if active
            && !switching
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(old);
        }
        let version = self.verified_version(bin)?;
        let file = self.file("meilisearch.toml")?;
        let cwd = self.start_directory(bin, &version, source)?;
        let mut doc = settings::document(&file.text)?;
        let settings = settings::Settings::parse_in(&doc, Some(&cwd))?;
        settings.check_paths(&cwd, &version)?;
        if matches!(action, ServiceAction::RestartSaved { .. })
            && old.state == Phase::Running
            && lock(&self.runtime)?
                .as_ref()
                .is_some_and(|plan| plan.bin == bin && plan.revision == file.revision)
        {
            return Ok(old);
        }
        let current = lock(&self.runtime)?.as_ref().map(|p| p.settings.port);
        let reservation = if current == Some(settings.port) {
            None
        } else {
            Some(
                TcpListener::bind((Ipv4Addr::LOCALHOST, settings.port))
                    .map_err(|_| Error::new("listen", "Meilisearch listen port is unavailable"))?,
            )
        };
        // Keep the private launcher's existing telemetry opt-out even when
        // editing an old TOML that explicitly enables analytics.
        doc["no_analytics"] = toml_edit::value(true);
        doc["http_addr"] = toml_edit::value(format!("127.0.0.1:{}", settings.port));
        let work = tempfile::Builder::new()
            .prefix("search-")
            .tempdir_in(self.owner.create_subdirectory(Path::new("runtime"))?)?;
        use std::os::unix::fs::OpenOptionsExt;
        fs::File::options()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(work.path().join("meilisearch.toml"))?
            .write_all(doc.to_string().as_bytes())?;
        let plan = Arc::new(Plan {
            source,
            bin: bin.into(),
            settings,
            cwd,
            version,
            config: file.path,
            revision: file.revision,
            work,
        });
        let previous = lock(&self.runtime)?.take();
        if active && let Err(error) = self.stop(action) {
            if lock(&self.service)?.has_child() {
                *lock(&self.runtime)? = previous;
            }
            return Err(error);
        }
        drop(reservation);
        let mut intent = action;
        let failure = match self.start(plan, &mut intent) {
            Ok(status) => return Ok(status),
            Err(e) => e,
        };
        if lock(&self.service)?.has_child() {
            self.stop(ServiceAction::Stop)?;
        }
        if matches!(failure.code, "superseded" | "closing") {
            return Err(failure);
        }
        if let Some(old) = previous {
            match self.start(old, &mut intent) {
                Ok(status) => {
                    return Err(Error::new(
                        failure.code,
                        format!(
                            "{}. Restored prior Meilisearch instance (PID {}).",
                            failure.message,
                            status.pid.unwrap_or_default()
                        ),
                    ));
                }
                Err(error) => {
                    if lock(&self.service)?.has_child() {
                        self.stop(ServiceAction::Stop)?;
                    }
                    if matches!(error.code, "superseded" | "closing") {
                        return Err(error);
                    }
                    let message = format!(
                        "{}. Restoring prior Meilisearch instance failed: {}",
                        failure.message, error.message
                    );
                    lock(&self.service)?.failed(message.clone());
                    return Err(Error::new("recovery", message));
                }
            }
        }
        lock(&self.service)?.failed(failure.message.clone());
        Err(failure)
    }
}

#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
#[test]
fn listener_is_bound_to_the_actual_process_executable() {
    assert_eq!(
        listener_executable(std::process::id()).unwrap(),
        std::env::current_exe().unwrap().canonicalize().unwrap()
    );
}
