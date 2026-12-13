//! Bind an HTTP health probe to its supervised child before sending authentication.
use flyenv_shared::{Error, Result};
use std::{
    fs, io,
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    path::Path,
    process::{Command, Output},
    time::Duration,
};

/// Reserve a candidate listener, unless the current owned service must release it first.
pub fn reserve_listener(
    bind: SocketAddr,
    peer: SocketAddr,
    owned: impl IntoIterator<Item = (u32, SocketAddr, SocketAddr)>,
) -> io::Result<Option<TcpListener>> {
    let occupied = match TcpListener::bind(bind) {
        Ok(listener) => return Ok(Some(listener)),
        Err(error) if error.kind() == io::ErrorKind::AddrInUse => error,
        Err(error) => return Err(error),
    };
    for (pid, previous, connected) in owned {
        if previous.port() != bind.port() {
            continue;
        }
        let same_family = previous.is_ipv4() == bind.is_ipv4();
        let overlapping = connected.ip() == peer.ip()
            || (previous.ip().is_unspecified() && (same_family || previous.is_ipv6()))
            || (bind.ip().is_unspecified() && (same_family || bind.is_ipv6()));
        if overlapping
            && (owned_connection_at(pid, peer).is_ok()
                || (bind.ip().is_unspecified() && owned_connection_at(pid, connected).is_ok()))
        {
            return Ok(None);
        }
    }
    Err(occupied)
}
pub fn owned_connection(pid: u32, port: u16) -> Result<TcpStream> {
    owned_connection_at(pid, SocketAddr::from((Ipv4Addr::LOCALHOST, port)))
}

pub fn owned_connection_at(pid: u32, addr: SocketAddr) -> Result<TcpStream> {
    let timeout = Duration::from_millis(650);
    let socket = TcpStream::connect_timeout(&addr, timeout)?;
    socket.set_read_timeout(Some(timeout))?;
    socket.set_write_timeout(Some(timeout))?;
    let endpoint = format!("n{}->{}", socket.peer_addr()?, socket.local_addr()?);
    let output = sockets(pid, &["-iTCP", "-Fn"])?;
    if !output.status.success()
        || !String::from_utf8_lossy(&output.stdout)
            .lines()
            .any(|l| l == endpoint)
    {
        return Err(Error::new(
            "ownership",
            "Panel socket ownership not confirmed",
        ));
    }
    Ok(socket)
}

pub fn require_ipv4_listener(pid: u32, port: u16) -> Result<()> {
    let output = sockets(pid, &["-i4TCP", "-sTCP:LISTEN", "-Fn"])?;
    let expected = format!("n127.0.0.1:{port}");
    if !output.status.success()
        || !String::from_utf8_lossy(&output.stdout)
            .lines()
            .any(|name| name == expected)
    {
        return Err(Error::new(
            "ownership",
            "IPv4 loopback listener ownership not confirmed",
        ));
    }
    Ok(())
}

fn sockets(pid: u32, filters: &[&str]) -> Result<Output> {
    let tool = ["/usr/sbin/lsof", "/usr/bin/lsof", "/sbin/lsof"]
        .into_iter()
        .find(|p| Path::new(p).is_file())
        .ok_or_else(|| Error::new("platform", "Listener ownership inspection unavailable"))?;
    let mut cmd = Command::new(tool);
    cmd.args(["-nP", "-a", "-p", &pid.to_string()])
        .args(filters);
    flyenv_platform::command::command_output(&mut cmd, Duration::from_secs(2)).map_err(Into::into)
}

pub fn retire_markers(
    root: &Path,
    pid_name: &str,
    port_name: &str,
    owned: Option<u32>,
) -> Result<()> {
    let file = root.join(pid_name);
    if file.try_exists()? || file.is_symlink() {
        crate::files::checked_private_file(&file, root)?;
        let pid = fs::read_to_string(&file)?
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|p| *p > 1)
            .ok_or_else(|| Error::new("ownership", "Unrecognized panel PID record"))?;
        if owned != Some(pid) {
            #[cfg(unix)]
            {
                let probe = flyenv_platform::command::command_output(
                    Command::new("/bin/ps").args(["-p", &pid.to_string(), "-o", "pid="]),
                    Duration::from_secs(2),
                )?;
                if probe.status.code() != Some(1) {
                    return Err(Error::new(
                        "ownership",
                        "Existing panel PID is not owned by this session",
                    ));
                }
            }
            #[cfg(not(unix))]
            return Err(Error::new("platform", "PID ownership unavailable"));
        }
        fs::remove_file(file)?;
    }
    let file = root.join(port_name);
    if file.try_exists()? || file.is_symlink() {
        crate::files::checked_private_file(&file, root)?;
        fs::remove_file(file)?;
    }
    Ok(())
}
