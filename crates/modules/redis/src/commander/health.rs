use super::secrets::Credentials;
use base64::{Engine, engine::general_purpose::STANDARD};
use flyenv_shared::{Error, Result};
use std::io::{BufRead, BufReader, Read, Write};

// Attest this connected socket, including its unique ephemeral peer port,
// before transmitting Basic credentials to the listener.
pub(super) fn authenticated(pid: u32, port: u16, credentials: &Credentials) -> Result<()> {
    let mut socket = flyenv_core::web_panel::owned_connection(pid, port)?;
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
