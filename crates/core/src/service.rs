//! Runtime identity and state of a service child owned by one module.
use flyenv_platform::process::OwnedProcess;
use std::{io, path::Path};

pub use flyenv_module_api::service::{Phase, ServiceStatus};

#[derive(Default)]
pub struct OwnedService {
    child: Option<OwnedProcess>,
    status: ServiceStatus,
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

    pub fn has_child(&self) -> bool {
        self.child.is_some()
    }

    pub fn starting(&mut self, executable: &Path) {
        self.status = ServiceStatus {
            state: Phase::Starting,
            bin: Some(executable.into()),
            ..Default::default()
        };
    }

    pub fn attach(&mut self, child: OwnedProcess) {
        self.child = Some(child);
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
        platform_stop: impl FnOnce(&Path) -> Result<(), E>,
    ) -> Result<(), E> {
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
