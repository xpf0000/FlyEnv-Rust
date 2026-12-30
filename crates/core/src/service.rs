//! Runtime identity and state of a service child owned by one module.
use flyenv_module_api::service::ServiceAction;
use flyenv_platform::process::OwnedProcess;
use flyenv_shared::{Error, Result, lock};
use std::{
    io,
    path::Path,
    sync::{
        Mutex, MutexGuard, TryLockError,
        atomic::{AtomicU64, Ordering},
    },
};

fn next_generation() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

pub use flyenv_module_api::service::{Phase, ServiceStatus};

#[derive(Default)]
pub struct OwnedService {
    child: Option<OwnedProcess>,
    status: ServiceStatus,
    applying_config: bool,
    stop_timed_out: bool,
}

impl OwnedService {
    pub fn observe(&mut self, name: &str) -> io::Result<ServiceStatus> {
        self.observe_with_exit(|exit| format!("{name} exited ({exit})"))
    }

    pub fn observe_with_exit(
        &mut self,
        message: impl FnOnce(std::process::ExitStatus) -> String,
    ) -> io::Result<ServiceStatus> {
        if let Some(child) = &mut self.child
            && let Some(exit) = child.try_wait()?
        {
            self.child = None;
            self.stop_timed_out = false;
            self.status.pid = None;
            if self.status.state == Phase::Stopping {
                self.status.state = Phase::Stopped;
            } else {
                self.failed(message(exit));
            }
        }
        // A failed stop restores the live row, but a delayed exit still belongs
        // to that stop. Keep the underlying phase until the child is reaped.
        #[cfg(unix)]
        if self.stop_timed_out
            && self.status.state == Phase::Stopping
            && self
                .status
                .pid
                .is_some_and(|pid| self.owns_group_member(pid))
        {
            let mut visible = self.status.clone();
            visible.state = Phase::Running;
            return Ok(visible);
        }
        Ok(self.status.clone())
    }

    /// Record explicit intent even when a configuration restart is already stopping.
    /// The caller holds the operation guard through validation, stop and launch.
    pub fn operation<'a>(
        owner: &'a Mutex<Self>,
        operations: &'a Mutex<()>,
        action: ServiceAction,
        bin: Option<&Path>,
    ) -> Result<ServiceOperation<'a>> {
        let mut state = lock(owner)?;
        if action == ServiceAction::Stop
            && let Some(target) = bin
            && state.status.bin.as_deref() != Some(target)
        {
            return Err(Error::new(
                "superseded",
                "A different service version owns this operation",
            ));
        }
        let saved = matches!(action, ServiceAction::RestartSaved { .. });
        if !saved {
            state.status.generation = next_generation();
        }
        let operation = match operations.try_lock() {
            Ok(guard) => guard,
            Err(TryLockError::WouldBlock) if !saved && state.applying_config => {
                let intent = state.status.generation;
                drop(state);
                let guard = lock(operations)?;
                state = lock(owner)?;
                if state.status.generation != intent {
                    return Err(Error::new(
                        "superseded",
                        "A newer service action took precedence",
                    ));
                }
                guard
            }
            Err(TryLockError::WouldBlock) => {
                return Err(Error::new("busy", "Service operation in progress"));
            }
            Err(TryLockError::Poisoned(_)) => {
                return Err(Error::new("internal", "Service lock poisoned"));
            }
        };
        if saved {
            state.check_before_stop(action)?;
            if state.status.bin.as_deref() != bin {
                return Err(Error::new(
                    "superseded",
                    "The configuration target is no longer running",
                ));
            }
        }
        state.applying_config = saved;
        Ok(ServiceOperation {
            owner,
            _operation: operation,
        })
    }

    /// Recheck before stopping and again under the owner lock when spawning.
    pub fn require_intent(&self, action: ServiceAction) -> Result<()> {
        if let ServiceAction::RestartSaved { generation } = action {
            flyenv_platform::command::check_active().map_err(|e| Error::new("closing", e))?;
            if generation != self.status.generation {
                return Err(Error::new(
                    "superseded",
                    "A newer service action replaced this configuration restart",
                ));
            }
        }
        Ok(())
    }

    pub fn check_before_stop(&mut self, action: ServiceAction) -> Result<()> {
        self.require_intent(action)?;
        if matches!(action, ServiceAction::RestartSaved { .. })
            && (self.observe("Service")?.state != Phase::Running || !self.has_child())
        {
            return Err(Error::new(
                "superseded",
                "The owned service is no longer running",
            ));
        }
        Ok(())
    }

    #[cfg(target_os = "linux")]
    pub fn supervised_command_matches(&self, pid: u32) -> Option<bool> {
        self.child.as_ref()?.supervised_command_matches(pid)
    }

    #[cfg(target_os = "linux")]
    pub fn supervised_loopback_listener(&self, pid: u32, port: u16) -> Option<bool> {
        self.child.as_ref()?.supervised_loopback_listener(pid, port)
    }

    #[cfg(unix)]
    pub fn owns_group_member(&self, pid: u32) -> bool {
        self.child
            .as_ref()
            .is_some_and(|child| child.owns_group_member(pid))
    }
    #[cfg(target_os = "macos")]
    pub fn process_group(&self) -> Option<u32> {
        self.child.as_ref().and_then(OwnedProcess::group_id)
    }
    /// Signal the verified foreground process while keeping its group supervisor alive.
    /// Stateful services can finish flushing before the ordinary group cleanup.
    #[cfg(unix)]
    pub fn begin_graceful_stop(&mut self) -> io::Result<bool> {
        self.begin_signal_stop(OwnedProcess::terminate_member, false)
    }

    #[cfg(unix)]
    pub fn begin_interrupt_stop(&mut self) -> io::Result<bool> {
        self.begin_signal_stop(OwnedProcess::interrupt_member, false)
    }

    /// A provider opts in only after its stop deadline expires. Polling never
    /// resends a signal. A new command has to prove group membership again.
    #[cfg(unix)]
    pub fn stop_timeout(&mut self, message: &'static str) -> Error {
        self.stop_timed_out = self.status.state == Phase::Stopping;
        Error::new("stopping", message)
    }

    /// An explicit user retry after a timeout rechecks group membership before
    /// signalling the same foreground PID. Polling never resends a signal.
    #[cfg(unix)]
    pub fn retry_graceful_stop(&mut self) -> io::Result<bool> {
        self.begin_signal_stop(OwnedProcess::terminate_member, true)
    }

    #[cfg(target_os = "macos")]
    pub fn retry_interrupt_stop(&mut self) -> io::Result<bool> {
        self.begin_signal_stop(OwnedProcess::interrupt_member, true)
    }

    #[cfg(unix)]
    fn begin_signal_stop(
        &mut self,
        signal: fn(&OwnedProcess, u32) -> io::Result<()>,
        retry: bool,
    ) -> io::Result<bool> {
        let Some(pid) = self.status.pid.filter(|&pid| self.owns_group_member(pid)) else {
            return Ok(false);
        };
        if retry || self.stop_timed_out || self.status.state != Phase::Stopping {
            signal(
                self.child
                    .as_ref()
                    .ok_or_else(|| io::Error::other("Missing child process"))?,
                pid,
            )?;
            self.status.state = Phase::Stopping;
            self.stop_timed_out = false;
            self.status.error = None;
        }
        Ok(true)
    }
    #[cfg(windows)]
    pub fn windows_listener(&self, port: u16) -> io::Result<Option<u32>> {
        self.child
            .as_ref()
            .map(|child| child.windows_listener(port))
            .transpose()
            .map(Option::flatten)
    }

    #[cfg(windows)]
    pub fn stop_owned_job(&mut self) -> io::Result<()> {
        if let Some(child) = &mut self.child {
            child.terminate_job()?;
            self.status.state = Phase::Stopping;
        } else {
            self.status.state = Phase::Stopped;
        }
        self.status.error = None;
        Ok(())
    }

    pub fn has_child(&self) -> bool {
        self.child.is_some()
    }

    pub fn starting(&mut self, executable: &Path) {
        self.stop_timed_out = false;
        self.status = ServiceStatus {
            state: Phase::Starting,
            generation: next_generation(),
            bin: Some(executable.into()),
            ..Default::default()
        };
    }

    pub fn attach(&mut self, child: OwnedProcess) {
        self.child = Some(child);
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn external_error(&mut self, message: String) {
        self.status.error = Some(message);
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn external_exit(&mut self) {
        self.status.pid = None;
        self.status.state = Phase::Stopped;
        self.status.error = None;
    }

    pub fn ready(&mut self, pid: u32) {
        self.status.state = Phase::Running;
        self.status.pid = Some(pid);
    }

    pub fn failed(&mut self, message: String) {
        self.status.state = Phase::Error;
        self.status.error = Some(message);
    }

    pub fn request_stop<E>(
        &mut self,
        platform_stop: impl FnOnce(&Path) -> std::result::Result<(), E>,
    ) -> std::result::Result<(), E> {
        self.stop_timed_out = false;
        self.status.error = None;
        if let Some(child) = self.child.as_mut() {
            self.status.state = Phase::Stopping;
            // starting() sets the binary before attach().
            let executable = self.status.bin.as_deref().unwrap_or(Path::new(""));
            child.request_stop(|| platform_stop(executable))?;
        } else {
            self.status.state = Phase::Stopped;
        }
        Ok(())
    }
}

pub struct ServiceOperation<'a> {
    owner: &'a Mutex<OwnedService>,
    _operation: MutexGuard<'a, ()>,
}

impl Drop for ServiceOperation<'_> {
    fn drop(&mut self) {
        self.owner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .applying_config = false;
    }
}

#[cfg(all(test, target_os = "macos"))]
mod retry_tests {
    use super::*;
    use std::{
        fs,
        process::Command,
        thread,
        time::{Duration, Instant},
    };

    fn wait(mut check: impl FnMut() -> io::Result<bool>) -> io::Result<()> {
        let deadline = Instant::now() + Duration::from_secs(5);
        while !check()? {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(25));
        }
        Ok(())
    }

    fn pending_stop(root: &Path) -> io::Result<OwnedService> {
        let receipt = root.join("pid");
        let mut cmd = Command::new("/bin/sh");
        cmd.current_dir(root).args([
            "-c",
            r#"trap 'if test -f first; then exit 0; else touch first; fi' TERM
touch ready
while ! test -f finish; do sleep 0.05; done"#,
        ]);
        let mut service = OwnedService::default();
        service.starting(Path::new("/bin/sh"));
        service.attach(OwnedProcess::start_group(
            cmd,
            fs::File::create(root.join("out"))?,
            fs::File::create(root.join("err"))?,
            &receipt,
        )?);
        wait(|| Ok(root.join("ready").try_exists()? && receipt.try_exists()?))?;
        let pid = fs::read_to_string(receipt)?
            .trim()
            .parse()
            .map_err(io::Error::other)?;
        service.ready(pid);
        assert!(service.begin_graceful_stop()?);
        wait(|| root.join("first").try_exists())?;
        assert_eq!(service.observe("fixture")?.state, Phase::Stopping);
        Ok(service)
    }

    #[test]
    fn explicit_retry_rechecks_owner_and_resends_after_ignored_term() -> io::Result<()> {
        let temp = tempfile::tempdir()?;
        let mut service = pending_stop(temp.path())?;
        assert!(service.retry_graceful_stop()?);
        wait(|| Ok(service.observe("fixture")?.state == Phase::Stopped))?;
        assert!(!service.retry_graceful_stop()?);
        Ok(())
    }

    #[test]
    fn a_stop_timeout_restores_only_the_owned_pid_until_a_new_stop_or_late_exit() -> io::Result<()>
    {
        for retry in [true, false] {
            let temp = tempfile::tempdir()?;
            let mut service = pending_stop(temp.path())?;
            let prior = service.observe("fixture")?;
            assert_eq!(service.stop_timeout("timed out").code, "stopping");
            for _ in 0..3 {
                let state = service.observe("fixture")?;
                assert_eq!(state.state, Phase::Running);
                assert_eq!(state.pid, prior.pid);
                assert_eq!(state.generation, prior.generation);
                assert_eq!(state.bin, prior.bin);
                assert!(state.error.is_none());
                assert!(state.pid.is_some_and(|pid| service.owns_group_member(pid)));
            }
            if retry {
                assert!(service.begin_graceful_stop()?);
            } else {
                fs::write(temp.path().join("finish"), "")?;
            }
            wait(|| Ok(service.observe("fixture")?.state == Phase::Stopped))?;
            let ended = service.observe("fixture")?;
            assert!(ended.pid.is_none() && ended.error.is_none());
            assert!(!service.has_child());
        }
        Ok(())
    }
}
