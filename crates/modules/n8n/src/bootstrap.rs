//! Only talk to the socket held by the service process. Never follow redirects
//! or send credentials to a proxy, a reused port or another local application.
use super::*;
use flyenv_core::web_panel::owned_connection;
use std::{
    io::{ErrorKind, Read, Write},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

pub(super) struct Bootstrap {
    stop: mpsc::Sender<()>,
    thread: Option<thread::JoinHandle<()>>,
}
impl Drop for Bootstrap {
    fn drop(&mut self) {
        self.stop.send(()).unwrap_or_else(|_| {
            // A closed receiver means the worker no longer needs a stop signal.
        });
        if let Some(worker) = self.thread.take() {
            let _ = worker.join();
        }
    }
}
fn request(pid: u32, port: u16, payload: Option<&[u8]>, stop: &mpsc::Receiver<()>) -> Result<u16> {
    let until = Instant::now() + Duration::from_secs(if payload.is_some() { 10 } else { 3 });
    let mut socket = owned_connection(pid, port)?;
    if !matches!(stop.try_recv(), Err(mpsc::TryRecvError::Empty)) {
        return Err(invalid());
    }
    let address = format!("127.0.0.1:{port}");
    if let Some(body) = payload {
        write!(
            socket,
            "POST /rest/owner/setup HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
            body.len()
        )?;
        socket.write_all(body)?;
    } else {
        write!(
            socket,
            "GET /healthz HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n"
        )?;
    }
    status_line(&mut socket, stop, until)
}
fn status_line(
    socket: &mut std::net::TcpStream,
    stop: &mpsc::Receiver<()>,
    until: Instant,
) -> Result<u16> {
    let mut bytes = [0u8; 1024];
    let mut used = 0;
    while used < bytes.len()
        && Instant::now() < until
        && matches!(stop.try_recv(), Err(mpsc::TryRecvError::Empty))
    {
        socket.set_read_timeout(Some(Duration::from_millis(150)))?;
        match socket.read(&mut bytes[used..]) {
            Ok(0) => break,
            Ok(n) => {
                used += n;
                if let Some(end) = bytes[..used].iter().position(|c| *c == b'\n') {
                    let line = std::str::from_utf8(&bytes[..end]).map_err(|_| invalid())?;
                    return line
                        .split_whitespace()
                        .nth(1)
                        .and_then(|v| v.parse().ok())
                        .ok_or_else(invalid);
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    ErrorKind::TimedOut | ErrorKind::WouldBlock | ErrorKind::Interrupted
                ) =>
            {
                continue;
            }
            Err(e) => return Err(e.into()),
        }
    }
    Err(Error::new(
        "setupTimeout",
        "n8n owner setup was cancelled or timed out",
    ))
}
impl Bootstrap {
    pub(super) fn launch(
        plan: &Arc<service::Plan>,
        pid: u32,
        mut log: std::fs::File,
    ) -> Option<Self> {
        let get = |k: &str| {
            plan.values
                .get(k)
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
        };
        let email = get("N8N_OWNER_EMAIL")?;
        let password = get("N8N_OWNER_PASSWORD")?;
        let port = get("N8N_PORT").unwrap_or("5678").parse().ok()?;
        if plan
            .dir
            .join("database.sqlite")
            .try_exists()
            .unwrap_or(true)
        {
            return None;
        }
        let payload=serde_json::to_vec(&serde_json::json!({"email":email,"firstName":"n8n","lastName":"Admin","password":password})).ok()?;
        let (stop, receiver) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("n8n-owner".into())
            .spawn(move || {
                for _ in 0..30 {
                    if !matches!(
                        receiver.recv_timeout(Duration::from_secs(2)),
                        Err(mpsc::RecvTimeoutError::Timeout)
                    ) {
                        return;
                    }
                    if matches!(request(pid, port, None, &receiver), Ok(200)) {
                        if !matches!(receiver.try_recv(), Err(mpsc::TryRecvError::Empty)) {
                            return;
                        }
                        let message = match request(pid, port, Some(&payload), &receiver) {
                            Ok(200..=299) => "Owner account configured successfully",
                            Ok(400 | 401 | 403) => "Owner account already configured",
                            _ => "Auto owner setup failed",
                        };
                        let _ = writeln!(log, "n8n: {message}");
                        return;
                    }
                }
                let _ = writeln!(log, "n8n: Owner setup timed out waiting for health");
            })
            .ok()?;
        Some(Self {
            stop,
            thread: Some(thread),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{TcpListener, TcpStream};

    #[test]
    fn slow_response_and_stop_signal_have_distinct_outcomes() -> Result<()> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let mut socket = TcpStream::connect(listener.local_addr()?)?;
        let (mut server, _) = listener.accept()?;
        let (stop, receiver) = mpsc::channel();
        let task = thread::spawn(move || {
            thread::sleep(Duration::from_millis(850));
            server.write_all(b"HTTP/1.1 200 OK\r\n").unwrap();
            server
        });
        assert_eq!(
            status_line(
                &mut socket,
                &receiver,
                Instant::now() + Duration::from_secs(3)
            )?,
            200
        );
        let _server = task.join().unwrap();
        let start = Instant::now();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(100));
            let _ = stop.send(());
        });
        assert!(status_line(&mut socket, &receiver, start + Duration::from_secs(10)).is_err());
        assert!(start.elapsed() < Duration::from_secs(2));
        Ok(())
    }
}
