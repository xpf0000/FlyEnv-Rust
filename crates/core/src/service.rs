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
}

impl OwnedService {
    pub fn observe(&mut self, name: &str) -> io::Result<ServiceStatus> {
        if let Some(child) = &mut self.child
            && let Some(exit) = child.try_wait()?
        {
            self.child = None;
            self.status.pid = None;
            if self.status.state == Phase::Stopping {
                self.status.state = Phase::Stopped;
            } else {
                self.failed(format!("{name} exited ({exit})"));
            }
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

    /// An explicit user retry after a timeout rechecks group membership before
    /// signalling the same foreground PID. Polling never resends a signal.
    #[cfg(target_os = "macos")]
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
        if retry || self.status.state != Phase::Stopping {
            signal(
                self.child
                    .as_ref()
                    .ok_or_else(|| io::Error::other("Missing child process"))?,
                pid,
            )?;
            self.status.state = Phase::Stopping;
            self.status.error = None;
        }
        Ok(true)
    }
    pub fn has_child(&self) -> bool {
        self.child.is_some()
    }

    pub fn starting(&mut self, executable: &Path) {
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

    #[test]
    fn explicit_retry_rechecks_owner_and_resends_after_ignored_term() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let receipt = root.join("pid");
        let mut cmd = Command::new("/bin/sh");
        cmd.current_dir(root).args([
            "-c",
            r#"trap 'if test -f first; then exit 0; else touch first; fi' TERM
touch ready
while true; do sleep 0.05; done"#,
        ]);
        let mut service = OwnedService::default();
        service.starting(Path::new("/bin/sh"));
        service.attach(
            OwnedProcess::start_group(
                cmd,
                fs::File::create(root.join("out")).unwrap(),
                fs::File::create(root.join("err")).unwrap(),
                &receipt,
            )
            .unwrap(),
        );
        let wait = |mut check: Box<dyn FnMut() -> bool + '_>| {
            let deadline = Instant::now() + Duration::from_secs(5);
            while !check() {
                assert!(Instant::now() < deadline);
                thread::sleep(Duration::from_millis(25));
            }
        };
        wait(Box::new(|| root.join("ready").exists() && receipt.exists()));
        let pid = fs::read_to_string(receipt).unwrap().trim().parse().unwrap();
        service.ready(pid);
        assert!(service.begin_graceful_stop().unwrap());
        wait(Box::new(|| root.join("first").exists()));
        assert_eq!(service.observe("fixture").unwrap().state, Phase::Stopping);
        assert!(service.retry_graceful_stop().unwrap());
        wait(Box::new(|| {
            service.observe("fixture").unwrap().state == Phase::Stopped
        }));
        assert!(!service.retry_graceful_stop().unwrap());
    }
}
