use super::*;
use flyenv_core::{files::checked_private_file, web_panel::owned_connection};
use flyenv_platform::process::OwnedProcess;
use std::{
    fs::File,
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener},
    os::unix::fs::OpenOptionsExt,
    thread,
    time::{Duration, Instant},
};

pub(super) struct Session {
    process: OwnedProcess,
    pub pid: u32,
    pub port: u16,
    pub target: Target,
    pub python: PathBuf,
    pub package: PathBuf,
    _work: tempfile::TempDir,
}
impl Session {
    pub fn alive(&mut self) -> Result<bool> {
        Ok(self.process.try_wait()?.is_none())
    }
    pub fn healthy(&self) -> Result<()> {
        if !self.process.owns_group_member(self.pid) {
            return Err(Error::new("ownership", "pgAdmin process ownership changed"));
        }
        let mut connection = owned_connection(self.pid, self.port)?;
        write!(
            connection,
            "GET /browser/ HTTP/1.0\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n",
            self.port
        )?;
        let mut response = Vec::new();
        connection.take(256 * 1024).read_to_end(&mut response)?;
        let response = String::from_utf8_lossy(&response);
        let valid = response.split_once("\r\n\r\n").is_some_and(|(head, body)| {
            head.split_whitespace().nth(1) == Some("200")
                && body.to_ascii_lowercase().contains("pgadmin")
        });
        if !valid {
            return Err(Error::new("ready", "pgAdmin desktop is not ready"));
        }
        Ok(())
    }
    pub fn stop(&mut self) -> Result<()> {
        stop_process(&mut self.process)
    }
}
fn stop_process(process: &mut OwnedProcess) -> Result<()> {
    process.request_stop(|| Err(Error::new("platform", "Unix supervision required")))?;
    let end = Instant::now() + Duration::from_secs(8);
    while process.try_wait()?.is_none() {
        if Instant::now() >= end {
            return Err(Error::new("stopping", "Waiting for pgAdmin to stop"));
        }
        thread::sleep(Duration::from_millis(40));
    }
    Ok(())
}
fn output(owner: &ManagedDirectory, name: &str) -> Result<File> {
    let dir = owner.create_subdirectory(Path::new("log"))?;
    let path = dir.join(name);
    if path.exists() || path.is_symlink() {
        checked_private_file(&path, &dir)?;
    }
    Ok(File::options()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(path)?)
}
pub(super) fn launch(
    owner: &ManagedDirectory,
    pkg: &package::Package,
    target: Target,
    bin: &Path,
    check: &dyn Fn() -> Result<()>,
) -> Result<Session> {
    let mut attempts = 0;
    let mut last = Error::new(
        "listen",
        "No free pgAdmin loopback port between 5050 and 5070",
    );
    for port in 5050..=5070 {
        check()?;
        let Ok(listener) = TcpListener::bind((Ipv4Addr::LOCALHOST, port)) else {
            continue;
        };
        let work = tempfile::Builder::new()
            .prefix("run-")
            .tempdir_in(&owner.path)?;
        let receipt = work.path().join("pid");
        let mut cmd = registration::desktop(pkg, owner, &owner.path.join("data"), port);
        cmd.arg(pkg.directory.join("pgAdmin4.py"));
        drop(listener);
        let mut process = OwnedProcess::start_group(
            cmd,
            output(owner, "pgadmin4.start.out.log")?,
            output(owner, "pgadmin4.start.err.log")?,
            &receipt,
        )?;
        let deadline = Instant::now() + Duration::from_secs(30);
        let prepare = (|| {
            loop {
                check()?;
                if let Some(status) = process.try_wait()? {
                    return Err(Error::new(
                        "start",
                        format!("pgAdmin exited ({status}); see its startup log"),
                    ));
                }
                if let Ok(s) = fs::read_to_string(&receipt)
                    && let Ok(pid) = s.trim().parse::<u32>()
                    && process.owns_group_member(pid)
                {
                    return Ok(pid);
                }
                if Instant::now() >= deadline {
                    return Err(Error::new("ready", "pgAdmin PID was not confirmed"));
                }
                thread::sleep(Duration::from_millis(50));
            }
        })();
        let pid = match prepare {
            Ok(pid) => pid,
            Err(error) => {
                stop_process(&mut process)?;
                check()?;
                last = error;
                attempts += 1;
                if attempts == 2 {
                    break;
                }
                continue;
            }
        };
        let mut session = Session {
            process,
            pid,
            port,
            target,
            python: bin.into(),
            package: pkg.directory.clone(),
            _work: work,
        };
        let ready = (|| {
            while Instant::now() < deadline {
                check()?;
                if !session.alive()? {
                    return Err(Error::new(
                        "start",
                        "pgAdmin exited before the desktop was ready; see its startup log",
                    ));
                }
                if session.healthy().is_ok() {
                    check()?;
                    return Ok(());
                }
                thread::sleep(Duration::from_millis(125));
            }
            Err(Error::new("ready", "pgAdmin desktop did not become ready"))
        })();
        match ready {
            Ok(()) => return Ok(session),
            Err(e) => {
                session.stop()?;
                check()?;
                last = e;
            }
        }
        attempts += 1;
        if attempts == 2 {
            break;
        }
    }
    Err(last)
}
