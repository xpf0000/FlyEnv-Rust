//! Only a process born under this Terminal dispatch can claim its project PID.
use super::{Instance, pid_file::ProjectPid};
use flyenv_platform::{command::check_active, process::local_peer_pid};
use flyenv_shared::{Error, Result, lock};
use flyenv_terminal::TerminalJob;
use std::{
    io::{ErrorKind, Write},
    os::unix::{fs::PermissionsExt, net::UnixListener},
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

pub(super) struct Gate {
    _directory: tempfile::TempDir,
    pub(super) path: PathBuf,
    listener: UnixListener,
}

impl Gate {
    pub(super) fn new() -> Result<Self> {
        // A short absolute path fits Darwin's sun_path even with a long data root.
        let directory = tempfile::Builder::new()
            .prefix("flyenv-project-")
            .permissions(std::fs::Permissions::from_mode(0o700))
            .tempdir_in("/tmp")?;
        let path = directory.path().join("launch");
        let listener = UnixListener::bind(&path)?;
        listener.set_nonblocking(true)?;
        Ok(Self {
            _directory: directory,
            path,
            listener,
        })
    }

    pub(super) fn wait(self, file: &ProjectPid) -> Result<(u32, TerminalJob)> {
        let until = Instant::now() + Duration::from_secs(10);
        let mut launcher: Option<TerminalJob> = None;
        loop {
            check_active()?;
            if let Some(job) = launcher.as_mut() {
                if let Some(pid) = file.terminal_candidate()? {
                    let service = job.register(pid)?;
                    if file.terminal_candidate()? != Some(pid) {
                        return Err(Error::new(
                            "ownership",
                            "Terminal PID changed during registration",
                        ));
                    }
                    return Ok((pid, service));
                }
            } else {
                match self.listener.accept() {
                    Ok((mut peer, _)) => {
                        check_active()?;
                        let job = TerminalJob::launcher(local_peer_pid(&peer)?)?;
                        peer.write_all(b"go\n")?;
                        launcher = Some(job);
                    }
                    Err(err) if err.kind() == ErrorKind::WouldBlock => {}
                    Err(err) => return Err(err.into()),
                }
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "start",
                    "Terminal did not publish a verified service PID",
                ));
            }
            thread::sleep(Duration::from_millis(50));
        }
    }
}

impl Instance {
    pub(super) fn stop_terminal(&self) -> Result<()> {
        // The per-project operation guard excludes other writers. Status reads
        // remain available during the TERM / INT confirmation window.
        let job = {
            let mut launch = lock(&self.launch)?;
            launch.stopping_terminal = launch.terminal.is_some();
            launch.terminal.clone()
        };
        if let Some(mut job) = job {
            let stopped = job.stop();
            let mut service = lock(&self.service)?;
            let mut launch = lock(&self.launch)?;
            launch.stopping_terminal = false;
            if let Err(err) = stopped {
                service.external_error(err.to_string());
                launch.terminal = Some(job);
                return Err(err.into());
            }
            launch.terminal = None;
            service.external_exit();
        }
        Ok(())
    }
}
