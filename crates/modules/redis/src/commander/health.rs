use super::secrets::Credentials;
use base64::{Engine, engine::general_purpose::STANDARD};
use flyenv_shared::{Error, Result};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpStream},
    path::Path,
    process::Command,
    time::Duration,
};

// Attest this connected socket, including its unique ephemeral peer port,
// before transmitting Basic credentials to the listener.
pub(super) fn authenticated(pid: u32, port: u16, credentials: &Credentials) -> Result<()> {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let timeout = Duration::from_millis(650);
    let mut socket = TcpStream::connect_timeout(&addr, timeout)?;
    socket.set_read_timeout(Some(timeout))?;
    socket.set_write_timeout(Some(timeout))?;
    let endpoint = format!(
        "n127.0.0.1:{port}->127.0.0.1:{}",
        socket.local_addr()?.port()
    );
    let tool = ["/usr/sbin/lsof", "/usr/bin/lsof", "/sbin/lsof"]
        .into_iter()
        .find(|p| Path::new(p).is_file())
        .ok_or_else(|| Error::new("platform", "Listener ownership inspection unavailable"))?;
    let mut cmd = Command::new(tool);
    cmd.args(["-nP", "-a", "-p", &pid.to_string(), "-iTCP", "-Fn"]);
    let output = flyenv_platform::command::command_output(&mut cmd, Duration::from_secs(2))?;
    if !output.status.success()
        || !String::from_utf8_lossy(&output.stdout)
            .lines()
            .any(|l| l == endpoint)
    {
        return Err(Error::new(
            "ownership",
            "Redis Commander socket ownership not confirmed",
        ));
    }
    let basic = STANDARD.encode(format!("{}:{}", credentials.login, credentials.password));
    write!(
        socket,
        "GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Basic {basic}\r\nConnection: close\r\n\r\n"
    )?;
    let mut first = String::new();
    BufReader::new(socket.take(1024)).read_line(&mut first)?;
    if first.split_whitespace().nth(1) != Some("200") {
        return Err(Error::new(
            "commanderHealth",
            "Redis Commander authentication failed",
        ));
    }
    Ok(())
}
