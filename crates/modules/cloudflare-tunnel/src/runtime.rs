//! One owner per local tunnel. Only the supervisor's private receipt grants
//! authority over a child. The visible PID file is never used for signalling.
use super::{Lease, api::validate_id};
use flyenv_core::{
    files,
    service::{OwnedService, Phase, ServiceStatus},
};
use flyenv_platform::{
    command::check_active,
    process::{OwnedProcess, process_arguments},
};
use flyenv_shared::{Error, Result};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

const ARGS: [&str; 3] = ["tunnel", "--no-autoupdate", "run"];
const POLL: Duration = Duration::from_millis(65);
// 1e1782a4: allow the default 30-second cloudflared drain plus cleanup.
const STOP_TIMEOUT: Duration = Duration::from_secs(40);

#[derive(Default)]
pub(super) struct Runtime {
    service: OwnedService,
    lease: Option<Lease>,
    record: Option<Record>,
}

struct Record {
    path: PathBuf,
    identity: String,
    pid: u32,
}

impl Record {
    fn publish(root: &Path, id: &str, pid: u32) -> Result<Self> {
        let path = root.join(format!("{id}.pid"));
        let mut staged = tempfile::NamedTempFile::new_in(root)?;
        write!(staged, "{pid}")?;
        staged.flush()?;
        let identity = files::file_id(&staged.as_file().metadata()?)?;
        staged.persist_noclobber(&path).map_err(|e| e.error)?;
        Ok(Self {
            path,
            identity,
            pid,
        })
    }

    fn retire(&self) -> Result<()> {
        let Some(root) = self.path.parent() else {
            return Err(Error::new("path", "Invalid PID record"));
        };
        if !self.path.try_exists()? || self.path.is_symlink() {
            return Ok(());
        }
        let path = files::checked_private_file(&self.path, root)?;
        let meta = path.metadata()?;
        if meta.len() <= 32
            && files::file_id(&meta)? == self.identity
            && fs::read_to_string(&path)?.trim() == self.pid.to_string()
        {
            fs::remove_file(path)?;
        }
        Ok(())
    }
}

fn matches_process(pid: u32, bin: &Path) -> Result<bool> {
    let (program, args) = process_arguments(pid)?;
    Ok(program == bin.as_os_str() && args.len() == 4 && args[1..] == ARGS)
}

impl Runtime {
    fn observe(&mut self) -> Result<ServiceStatus> {
        let status = self.service.observe("Cloudflared")?;
        if !self.service.has_child() {
            self.lease = None;
            if let Some(record) = &self.record {
                record.retire()?;
                self.record = None;
            }
        }
        Ok(status)
    }

    pub(super) fn pid(&mut self) -> Result<Option<u32>> {
        Ok(self.observe()?.pid)
    }

    pub(super) fn start(
        &mut self,
        root: &Path,
        id: &str,
        bin: &Path,
        token: &str,
        lease: Lease,
    ) -> Result<u32> {
        validate_id(id)?;
        check_active()?;
        let status = self.observe()?;
        if let Some(pid) = status.pid
            && status.state == Phase::Running
        {
            return Ok(pid);
        }
        if self.service.has_child() {
            return Err(Error::new("busy", "Wait for Cloudflared to stop"));
        }
        if token.trim().is_empty() || !bin.is_absolute() {
            return Err(Error::new(
                "argument",
                "Missing tunnel token or Cloudflared path",
            ));
        }
        let cwd = bin
            .parent()
            .ok_or_else(|| Error::new("path", "Invalid Cloudflared path"))?;
        lease()?;
        let mut command = Command::new(bin);
        command
            .current_dir(cwd)
            .args(ARGS)
            .envs(std::env::vars_os())
            .env("TUNNEL_TOKEN", token);
        let work = tempfile::tempdir_in(root)?;
        let receipt = work.path().join("launched.pid");
        let out = format!("{id}-out.log");
        let err = format!("{id}-error.log");
        files::remove_private_files(
            root,
            Path::new(""),
            &[out.clone(), err.clone(), format!("{id}.pid")],
        )?;
        let log = |name: &str| -> Result<fs::File> {
            let path = root.join(name);
            tempfile::NamedTempFile::new_in(root)?
                .persist_noclobber(&path)
                .map_err(|e| e.error)?;
            files::append_log_handle(&path, root)
        };
        let (stdout, stderr) = (log(&out)?, log(&err)?);
        lease()?;
        let child = OwnedProcess::start_group(command, stdout, stderr, &receipt)?;
        self.service.starting(bin);
        self.service.attach(child);
        self.lease = Some(lease);
        match self.wait_ready(root, id, bin, &receipt) {
            Ok(pid) => Ok(pid),
            Err(error) => {
                let mut message = format!("{} See {}.", error.message, root.join(err).display());
                if let Err(stop) = self.stop() {
                    message.push_str(&format!(" {}", stop.message));
                }
                Err(Error::new(error.code, message))
            }
        }
    }

    fn wait_ready(&mut self, root: &Path, id: &str, bin: &Path, receipt: &Path) -> Result<u32> {
        let start = Instant::now();
        loop {
            check_active()?;
            let status = self.service.observe("Cloudflared")?;
            if !self.service.has_child() {
                return Err(Error::new(
                    "start",
                    status
                        .error
                        .unwrap_or_else(|| "Cloudflared exited during startup".into()),
                ));
            }
            if start.elapsed() >= Duration::from_secs(2) {
                let private = files::checked_private_file(receipt, root)?;
                if private.metadata()?.len() <= 32
                    && let Ok(pid) = fs::read_to_string(private)?.trim().parse::<u32>()
                    && self.service.owns_group_member(pid)
                    && matches_process(pid, bin)?
                {
                    self.service.ready(pid);
                    self.record = Some(Record::publish(root, id, pid)?);
                    return Ok(pid);
                }
                return Err(Error::new(
                    "ownership",
                    "Cloudflared startup identity was not confirmed",
                ));
            }
            thread::sleep(POLL);
        }
    }

    pub(super) fn stop(&mut self) -> Result<()> {
        self.stop_for(STOP_TIMEOUT)
    }

    fn stop_for(&mut self, timeout: Duration) -> Result<()> {
        let status = self.observe()?;
        if !self.service.has_child() {
            return Ok(());
        }
        if let Some(pid) = status.pid {
            if self.service.owns_group_member(pid) {
                let bin = status
                    .bin
                    .as_deref()
                    .ok_or_else(|| Error::new("ownership", "Missing Cloudflared executable"))?;
                let signal = matches_process(pid, bin).and_then(|matched| {
                    if !matched {
                        return Err(Error::new(
                            "ownership",
                            "Cloudflared process identity changed",
                        ));
                    }
                    if status.state == Phase::Stopping {
                        self.service.retry_interrupt_stop()?;
                    } else {
                        self.service.begin_interrupt_stop()?;
                    }
                    Ok(())
                });
                if let Err(error) = signal
                    && self.service.owns_group_member(pid)
                    && self.pid()?.is_some()
                {
                    return Err(error);
                }
            }
        } else {
            // Failed before publishing a PID. Close only this launch's private
            // supervisor pipe, never trust a PID from the persistent directory.
            self.service.request_stop(|_| Ok::<_, Error>(()))?;
        }
        let start = Instant::now();
        loop {
            self.pid()?;
            if !self.service.has_child() {
                return Ok(());
            }
            if start.elapsed() >= timeout {
                return Err(Error::new(
                    "stopTimeout",
                    "Cloudflared has not exited. Retry Stop.",
                ));
            }
            thread::sleep(POLL);
        }
    }
}

#[cfg(test)]
mod tests;
