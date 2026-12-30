//! Native foreground services use the original signed Linux low-port RPC.
//! Only module-generated foreground arguments cross the boundary. The
//! application keeps its existing diagnostic handles and owns the session.
use super::{Endpoint, transfer};
use crate::process::OwnedProcess;
use flyenv_shared::{Error, Result};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs::File,
    io::{self, Read, Write},
    net::Shutdown,
    os::{
        fd::{AsFd, AsRawFd, BorrowedFd},
        unix::{
            net::{UnixDatagram, UnixStream},
            process::ExitStatusExt,
        },
    },
    path::Path,
    process::{Command, ExitStatus},
    time::{Duration, Instant},
};

/// ListenPorts.ts shares this numeric parser across Nginx and Numa.
pub fn port_from_address(token: &str, default: u16) -> Option<u16> {
    let address = token.trim_matches(['\'', '"']);
    let lower = address.to_ascii_lowercase();
    if ["unix:", "unix/", "fd:", "fd/"]
        .iter()
        .any(|prefix| lower.starts_with(prefix))
    {
        return None;
    }
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
    let value = if digits(address) {
        address
    } else if let Some((_, suffix)) = address.rsplit_once(':') {
        match suffix.split_once('-') {
            Some((start, end)) if digits(start) && digits(end) => start,
            _ if digits(suffix) => suffix,
            _ => return Some(default),
        }
    } else {
        return Some(default);
    };
    value.parse().ok().filter(|p| *p != 0)
}

fn threshold() -> u16 {
    std::fs::read_to_string("/proc/sys/net/ipv4/ip_unprivileged_port_start")
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(1024)
}
pub fn required(ports: impl IntoIterator<Item = u16>) -> bool {
    let limit = threshold();
    ports.into_iter().any(|p| p > 0 && p < limit)
}
pub fn denied(port: u16, error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::PermissionDenied && required([port])
}

// ServiceStart.ts only retries when this attempt produced a bind/listen
// permission error. Historical log lines and ordinary port conflicts do not qualify.
fn binding_error(output: &str) -> bool {
    let text = output.to_ascii_lowercase();
    let close = |left: &str, right: &str| {
        text.match_indices(left).any(|(i, _)| {
            let rest = &text[i + left.len()..];
            let after = &rest[..rest.floor_char_boundary(1280)];
            after
                .find(right)
                .is_some_and(|j| after[..j].encode_utf16().count() <= 300)
        })
    };
    ["bind", "listen"].iter().any(|action| {
        ["permission denied", "operation not permitted"]
            .iter()
            .any(|reason| close(action, reason) || close(reason, action))
    })
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    Nginx,
    Apache,
    Caddy,
    FrankenPhp,
    Tomcat,
    Numa,
}

// Field and environment order must match encoding/json's sorted map keys.
#[derive(Serialize)]
struct Launch<'a> {
    args: Vec<String>,
    bin: &'a Path,
    cwd: &'a Path,
    env: BTreeMap<String, String>,
    native: bool,
    service: Engine,
}

fn text(value: &std::ffi::OsStr) -> Result<String> {
    value.to_str().map(String::from).ok_or_else(super::invalid)
}

/// Local diagnostics may share the same file or filtered stream with stdout.
/// Observe only this child's stderr, before that merge and without reopening
/// the destination. Drain it through EOF even if the startup window is over.
fn observe_stderr(
    stderr: &File,
    watching: std::sync::Weak<()>,
) -> io::Result<(File, std::sync::mpsc::Receiver<bool>)> {
    let mut destination = stderr.try_clone()?;
    let (mut input, output) = io::pipe()?;
    let (report, result) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("service-stderr".into())
        .spawn(move || -> io::Result<()> {
            let mut bytes = [0u8; 8192 + 1280];
            let mut carry = 0;
            let mut found = false;
            loop {
                let n = match input.read(&mut bytes[carry..]) {
                    Ok(0) => return report.send(found).map_err(io::Error::other),
                    Ok(n) => n,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) => return Err(e),
                };
                let end = carry + n;
                // A failed destination must not hide bind errors during startup.
                let written = destination.write_all(&bytes[carry..end]);
                if watching.strong_count() == 0 {
                    // Continue draining even after a log closes. Dropping the
                    // reader early would break a running service's stderr pipe.
                    if let Err(error) =
                        written.and_then(|()| io::copy(&mut input, &mut destination))
                    {
                        io::copy(&mut input, &mut io::sink())?;
                        return Err(error);
                    }
                    return Ok(());
                }
                found |= binding_error(&String::from_utf8_lossy(&bytes[..end]));
                // Include UTF-8 sequences and matches split between reads.
                carry = end.min(1280);
                bytes.copy_within(end - carry..end, 0);
            }
        })?;
    Ok((File::from(std::os::fd::OwnedFd::from(output)), result))
}

/// Match ServiceStart.ts. Known low ports go directly to the signed route.
/// All early exits, including zero, qualify only on a fresh stderr match.
pub fn start(
    engine: Engine,
    ports: impl IntoIterator<Item = u16>,
    command: &Command,
    stdout: &File,
    stderr: &File,
    receipt: &Path,
) -> Result<OwnedProcess> {
    if !required(ports)
        && let Some(process) = ordinary(engine, command, stdout, stderr, receipt)?
    {
        return Ok(process);
    }
    launch(engine, command, stdout, stderr, receipt)
}

fn ordinary(
    engine: Engine,
    command: &Command,
    stdout: &File,
    stderr: &File,
    receipt: &Path,
) -> Result<Option<OwnedProcess>> {
    let watching = std::sync::Arc::new(());
    let (diagnostics, result) = observe_stderr(stderr, std::sync::Arc::downgrade(&watching))?;
    let mut process = if matches!(engine, Engine::Nginx) {
        OwnedProcess::start_with_config(
            Path::new(command.get_program()),
            &command
                .get_args()
                .map(ToOwned::to_owned)
                .collect::<Vec<_>>(),
            command.get_current_dir().ok_or_else(super::invalid)?,
            diagnostics,
            crate::process::StopSignal::Quit,
            None,
            Some(receipt),
        )?
    } else {
        // Keep the exact original for the one possible post-exit fallback.
        let mut local = Command::new(command.get_program());
        local
            .current_dir(command.get_current_dir().ok_or_else(super::invalid)?)
            .args(command.get_args())
            .env_clear()
            .envs(command.get_envs().filter_map(|(k, v)| Some((k, v?))));
        OwnedProcess::start_group(local, stdout.try_clone()?, diagnostics, receipt)?
    };
    let delay = if matches!(engine, Engine::Numa) {
        Duration::from_millis(500)
    } else {
        Duration::from_secs(2)
    };
    let until = Instant::now() + delay;
    loop {
        if process.try_wait()?.is_some() {
            // Bound the wait in case a detached descendant retained its fd.
            if result.recv_timeout(Duration::from_secs(1)) == Ok(true) {
                return Ok(None);
            }
            return Ok(Some(process));
        }
        if Instant::now() >= until || crate::command::check_active().is_err() {
            return Ok(Some(process));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn launch(
    engine: Engine,
    command: &Command,
    stdout: &File,
    stderr: &File,
    receipt: &Path,
) -> Result<OwnedProcess> {
    crate::command::check_active()?;
    let endpoint = Endpoint::system();
    let pid = endpoint.business_peer(&[super::maintenance::VERSION])?;
    let (mut channel, peer) = UnixStream::pair()?;
    let mut env = BTreeMap::new();
    if matches!(engine, Engine::Nginx) {
        for (key, value) in std::env::vars_os() {
            env.insert(text(&key)?, text(&value)?);
        }
    }
    for (key, value) in command.get_envs() {
        let key = text(key)?;
        if let Some(value) = value {
            env.insert(key, text(value)?);
        } else {
            env.remove(&key);
        }
    }
    let request = Launch {
        args: command.get_args().map(text).collect::<Result<_>>()?,
        bin: Path::new(command.get_program()),
        cwd: command.get_current_dir().ok_or_else(super::invalid)?,
        env,
        native: true,
        service: engine,
    };
    let probe = matches!(engine, Engine::Tomcat | Engine::Numa)
        .then(UnixDatagram::pair)
        .transpose()?;
    let mut files = vec![stdout.as_fd(), stderr.as_fd(), peer.as_fd()];
    if let Some((local, remote)) = &probe {
        local.set_read_timeout(Some(Duration::from_millis(400)))?;
        local.set_write_timeout(Some(Duration::from_millis(400)))?;
        files.push(remote.as_fd());
    }
    let channels = Some(files.as_slice());
    let (_, data) = endpoint.send(
        "service",
        "launchLowPort",
        &[request],
        Some(pid),
        true,
        channels,
    )?;
    drop(peer);
    let uncertain = || Error::new("helperUncertain", "No confirmed low-port service identity");
    let group = data
        .as_u64()
        .filter(|&p| p > 1 && p <= i32::MAX as u64)
        .ok_or_else(uncertain)? as u32;
    channel.set_read_timeout(Some(Duration::from_secs(3)))?;
    let mut bytes = [0; 4];
    channel.read_exact(&mut bytes).map_err(|_| uncertain())?;
    channel.set_nonblocking(true)?;
    let pid = u32::from_be_bytes(bytes);
    let supervisor = Supervisor {
        channel,
        probe: probe.map(|(local, _)| local),
        graceful_quit: matches!(engine, Engine::Nginx),
        group,
        pid,
        bytes: [0; 5],
        received: 0,
        exit: None,
    };
    if !supervisor.owns(pid) {
        return Err(uncertain());
    }
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = File::options()
        .write(true)
        .create(true)
        .truncate(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .mode(0o600)
        .open(receipt)?;
    writeln!(file, "{pid}")?;
    Ok(OwnedProcess::supervised(supervisor))
}

pub(super) fn transfer_files(
    stream: &mut UnixStream,
    files: &[BorrowedFd<'_>],
    deadline: Instant,
) -> io::Result<()> {
    let fds = files
        .iter()
        .map(|file| file.as_raw_fd())
        .collect::<Vec<_>>();
    let count = size_of_val(fds.as_slice()) as u32;
    let mut storage = [0usize; 8];
    let mut byte = b'F';
    let mut iov = libc::iovec {
        iov_base: (&raw mut byte).cast(),
        iov_len: 1,
    };
    // SAFETY: the zero-initialized msghdr is populated below. The word-aligned
    // control storage outlives sendmsg, and only the borrowed fds are copied.
    unsafe {
        let mut message: libc::msghdr = std::mem::zeroed();
        message.msg_iov = &raw mut iov;
        message.msg_iovlen = 1;
        message.msg_control = storage.as_mut_ptr().cast();
        message.msg_controllen = libc::CMSG_SPACE(count) as usize;
        if message.msg_controllen > size_of_val(&storage) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let header = libc::CMSG_FIRSTHDR(&message);
        if header.is_null() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        (*header).cmsg_len = libc::CMSG_LEN(count) as usize;
        (*header).cmsg_level = libc::SOL_SOCKET;
        (*header).cmsg_type = libc::SCM_RIGHTS;
        std::ptr::copy_nonoverlapping(
            fds.as_ptr().cast::<u8>(),
            libc::CMSG_DATA(header),
            count as usize,
        );
        transfer(stream, libc::POLLOUT, deadline, |s| {
            let n = libc::sendmsg(s.as_raw_fd(), &message, libc::MSG_NOSIGNAL);
            if n == 1 {
                Ok(1)
            } else if n < 0 {
                Err(io::Error::last_os_error())
            } else {
                Err(io::ErrorKind::WriteZero.into())
            }
        })?;
    }
    Ok(())
}

pub(crate) struct Supervisor {
    channel: UnixStream,
    probe: Option<UnixDatagram>,
    graceful_quit: bool,
    pub(crate) group: u32,
    pid: u32,
    bytes: [u8; 5],
    received: usize,
    exit: Option<ExitStatus>,
}
impl Supervisor {
    pub(crate) fn owns(&self, pid: u32) -> bool {
        if self.exit.is_some()
            || self.received != 0
            || pid != self.pid
            || pid <= 1
            || pid == self.group
            || pid > i32::MAX as u32
        {
            return false;
        }
        // SAFETY: queries only a positive, representable process ID.
        unsafe { libc::getpgid(pid as i32) == self.group as i32 }
    }
    // The second channel never accepts a process ID. A nonzero port queries
    // Tomcat's socket. A zero queries the exact Numa command we launched.
    pub(crate) fn probe(&self, pid: u32, port: u16) -> Option<bool> {
        let channel = self.probe.as_ref()?;
        if !self.owns(pid) {
            return Some(false);
        }
        let mut request = [0u8; 10];
        request[..2].copy_from_slice(&port.to_be_bytes());
        let mut response = [0u8; 11];
        Some(
            getrandom::fill(&mut request[2..]).is_ok()
                && channel.send(&request).is_ok_and(|n| n == request.len())
                && channel
                    .recv(&mut response)
                    .is_ok_and(|n| n == response.len())
                && response[..10] == request
                && response[10] == 1
                && self.owns(pid),
        )
    }
    pub(crate) fn signal(&self, signal: libc::c_int) -> io::Result<()> {
        let byte = match signal {
            libc::SIGINT => b'I',
            libc::SIGTERM => b'T',
            _ => return Err(io::ErrorKind::InvalidInput.into()),
        };
        (&self.channel).write_all(&[byte])
    }
    pub(crate) fn stop(&self) {
        if !self.graceful_quit || (&self.channel).write_all(b"Q").is_err() {
            let _ = self.channel.shutdown(Shutdown::Write);
        }
    }
    pub(crate) fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        while self.exit.is_none() {
            match self.channel.read(&mut self.bytes[self.received..]) {
                Ok(0) => {
                    // EOF follows group retirement. A partial or missing status is failure.
                    let status = match self.bytes[..self.received].try_into() {
                        Ok(bytes) => i32::from_be_bytes(bytes),
                        Err(_) => 1 << 8,
                    };
                    self.exit = Some(ExitStatus::from_raw(status));
                }
                Ok(n) => {
                    self.received += n;
                    if self.received > 4 {
                        self.exit = Some(ExitStatus::from_raw(1 << 8));
                    }
                }
                Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => break,
                Err(err) => return Err(err),
            }
        }
        Ok(self.exit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_new_binding_permission_failures_qualify() {
        for line in [
            "bind: Permission denied",
            "operation not permitted\nLISTEN",
            "listen TCP 80: PERMISSION DENIED",
        ] {
            assert!(binding_error(line))
        }
        for line in [
            "address already in use",
            "permission denied",
            "failed to listen",
            &format!("bind{}permission denied", " ".repeat(301)),
        ] {
            assert!(!binding_error(line))
        }
    }
}

#[cfg(test)]
#[path = "low_port_tests.rs"]
mod guest;
