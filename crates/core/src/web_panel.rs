//! Bind an HTTP health probe to its supervised child before sending authentication.
use flyenv_shared::{Error, Result};
use socket2::{Domain, Protocol, Socket, Type};
#[cfg(unix)]
use std::process::{Command, Output};
use std::{
    fs, io,
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    path::Path,
    time::Duration,
};

/// Reserve a candidate listener, unless the current owned service must release it first.
pub fn reserve_listener(
    bind: SocketAddr,
    peer: SocketAddr,
    owned: impl IntoIterator<Item = (u32, SocketAddr, SocketAddr)>,
) -> io::Result<Option<TcpListener>> {
    reserve(bind, peer, owned, ReusableSockets::TimeWait)
}

/// An HTTP client may keep its half of the connection open after the server
/// exits. A FIN_WAIT_2 socket cannot accept connections. As for TIME_WAIT,
/// Darwin must still show no overlapping listeners before the bind is retried.
pub fn reserve_http_listener(
    bind: SocketAddr,
    peer: SocketAddr,
    owned: impl IntoIterator<Item = (u32, SocketAddr, SocketAddr)>,
) -> io::Result<Option<TcpListener>> {
    reserve(bind, peer, owned, ReusableSockets::TimeWaitOrFinWait2)
}

enum ReusableSockets {
    TimeWait,
    TimeWaitOrFinWait2,
}

fn reserve(
    bind: SocketAddr,
    peer: SocketAddr,
    owned: impl IntoIterator<Item = (u32, SocketAddr, SocketAddr)>,
    reusable: ReusableSockets,
) -> io::Result<Option<TcpListener>> {
    #[cfg(not(target_os = "macos"))]
    let _ = reusable;
    let reserve = |reuse| -> io::Result<TcpListener> {
        // TcpListener::bind enables SO_REUSEADDR on Unix. An exclusive socket
        // must fail here when a different process owns part of a wildcard bind.
        let socket = Socket::new(Domain::for_address(bind), Type::STREAM, Some(Protocol::TCP))?;
        socket.set_reuse_address(reuse)?;
        if bind.is_ipv6() {
            socket.set_only_v6(!bind.ip().is_unspecified())?;
        }
        socket.bind(&bind.into())?;
        socket.listen(1)?;
        Ok(TcpListener::from(socket))
    };
    let occupied = match reserve(false) {
        Ok(listener) => return Ok(Some(listener)),
        Err(error) if error.kind() == io::ErrorKind::AddrInUse => error,
        Err(error) => return Err(error),
    };
    #[cfg(target_os = "macos")]
    let usage = tcp_port_usage(bind, reusable);
    for (pid, previous, connected) in owned {
        if previous.port() != bind.port() {
            continue;
        }
        let same_family = previous.is_ipv4() == bind.is_ipv4();
        let overlapping = connected.ip() == peer.ip()
            || (previous.ip().is_unspecified() && (same_family || previous.is_ipv6()))
            || (bind.ip().is_unspecified() && (same_family || bind.is_ipv6()));
        if !overlapping {
            continue;
        }
        #[cfg(target_os = "macos")]
        if !usage.as_ref().is_some_and(|usage| {
            !usage.listeners.is_empty() && usage.listeners.iter().all(|owner| *owner == Some(pid))
        }) {
            continue;
        }
        // Darwin already checked every listener overlapping the new bind.
        // Confirm the running endpoint still belongs to this PID even when
        // the new bind broadens from one address family to both.
        #[cfg(target_os = "macos")]
        let proof_endpoint = connected;
        #[cfg(not(target_os = "macos"))]
        let proof_endpoint = peer;
        if owned_connection_at(pid, proof_endpoint).is_ok() {
            return Ok(None);
        }
    }
    #[cfg(target_os = "macos")]
    if usage.is_some_and(|usage| usage.listeners.is_empty() && usage.retiring) {
        return reserve(true).map(Some);
    }
    Err(occupied)
}

#[cfg(target_os = "macos")]
#[derive(Default)]
struct PortUsage {
    listeners: Vec<Option<u32>>,
    retiring: bool,
}

/// An active LISTEN in either family can overlap an IPv6 wildcard.
#[cfg(target_os = "macos")]
fn tcp_port_usage(candidate: SocketAddr, reusable: ReusableSockets) -> Option<PortUsage> {
    use std::net::{IpAddr, Ipv6Addr};

    let mut command = Command::new("/usr/sbin/netstat");
    command.args(["-anv", "-p", "tcp"]);
    let table =
        flyenv_platform::command::command_output(&mut command, Duration::from_secs(2)).ok()?;
    if !table.status.success() {
        return None;
    }
    let mut usage = PortUsage::default();
    for line in String::from_utf8_lossy(&table.stdout).lines() {
        let mut fields = line.split_whitespace();
        let (wildcard, dual_stack) = match fields.next() {
            Some("tcp4") => (IpAddr::V4(Ipv4Addr::UNSPECIFIED), false),
            Some("tcp6") => (IpAddr::V6(Ipv6Addr::UNSPECIFIED), false),
            Some("tcp46") => (IpAddr::V6(Ipv6Addr::UNSPECIFIED), true),
            _ => continue,
        };
        let Some((host, port)) = fields.nth(2).and_then(|local| local.rsplit_once('.')) else {
            continue;
        };
        if port.parse::<u16>().ok() != Some(candidate.port()) {
            continue;
        }
        let state = fields.nth(1);
        if !(matches!(state, Some("LISTEN" | "TIME_WAIT"))
            || matches!(reusable, ReusableSockets::TimeWaitOrFinWait2)
                && state == Some("FIN_WAIT_2"))
        {
            continue;
        }
        let addr = if host == "*" {
            wildcard
        } else {
            let host = host.split_once('%').map_or(host, |(ip, _)| ip);
            host.parse::<IpAddr>().ok()?
        };
        let same_family = addr.is_ipv4() == candidate.is_ipv4();
        let shares_endpoint = addr == candidate.ip()
            || (addr.is_unspecified() && (same_family || dual_stack))
            || (candidate.ip().is_unspecified() && (same_family || candidate.is_ipv6()));
        if shares_endpoint {
            if state == Some("LISTEN") {
                // Netstat's four byte and buffer counters precede its PID column.
                usage
                    .listeners
                    .push(fields.nth(4).and_then(|pid| pid.parse().ok()));
            } else {
                usage.retiring = true;
            }
        }
    }
    Some(usage)
}

pub fn owned_connection(pid: u32, port: u16) -> Result<TcpStream> {
    owned_connection_at(pid, SocketAddr::from((Ipv4Addr::LOCALHOST, port)))
}

pub fn owned_connection_at(pid: u32, addr: SocketAddr) -> Result<TcpStream> {
    let timeout = Duration::from_millis(650);
    let socket = TcpStream::connect_timeout(&addr, timeout)?;
    socket.set_read_timeout(Some(timeout))?;
    socket.set_write_timeout(Some(timeout))?;
    #[cfg(windows)]
    if !flyenv_platform::process::owns_tcp_connection(
        pid,
        socket.peer_addr()?,
        socket.local_addr()?,
    )? {
        return Err(Error::new(
            "ownership",
            "Panel socket ownership not confirmed",
        ));
    }
    #[cfg(unix)]
    {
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
    }
    Ok(socket)
}

#[cfg(windows)]
pub fn require_ipv4_listener(pid: u32, port: u16) -> Result<()> {
    if !flyenv_platform::process::windows_listeners(pid)?.contains(&(Ipv4Addr::LOCALHOST, port)) {
        return Err(Error::new(
            "ownership",
            "IPv4 loopback listener ownership not confirmed",
        ));
    }
    Ok(())
}

#[cfg(unix)]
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

#[cfg(unix)]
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

#[cfg(all(test, target_os = "macos"))]
#[test]
fn http_client_holding_eof_is_not_a_listener() -> io::Result<()> {
    use std::io::Read;
    let server = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let address = server.local_addr()?;
    let mut client = TcpStream::connect(address)?;
    let (connection, _) = server.accept()?;
    drop(server);
    drop(connection);
    client.set_read_timeout(Some(Duration::from_secs(2)))?;
    assert_eq!(client.read(&mut [0; 1])?, 0);
    // A single FIN_WAIT_2 is sufficient. No auxiliary HTTP request can leave
    // a TIME_WAIT socket that would mask a failed immediate restart.
    assert!(reserve_listener(address, address, []).is_err());
    let reserved = reserve_http_listener(address, address, [])?.unwrap();
    assert_eq!(reserved.local_addr()?, address);
    assert!(reserve_http_listener(address, address, []).is_err());
    drop(client);
    Ok(())
}
