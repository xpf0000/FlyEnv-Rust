//! No access to production interfaces, ports or accounts. Both the control
//! socket and PASV sockets must bind to localhost.
use super::*;
use crate::User;
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{Shutdown, TcpStream as ClientSocket},
    os::unix::fs::symlink,
    path::Path,
    sync::Mutex,
};

const WAIT: Duration = Duration::from_secs(5);
fn local() -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, 0))
}
fn socket(address: SocketAddr) -> std::io::Result<ClientSocket> {
    assert!(address.ip().is_loopback());
    let socket = ClientSocket::connect_timeout(&address, WAIT)?;
    socket.set_read_timeout(Some(WAIT))?;
    socket.set_write_timeout(Some(WAIT))?;
    Ok(socket)
}
struct Client(BufReader<ClientSocket>);

#[cfg(test)]
impl Client {
    fn login(server: &Server, user: &str, pass: &str, expected: &str) -> Self {
        let mut this = Self(BufReader::new(socket(server.address).unwrap()));
        this.reply("220");
        this.command(&format!("USER {user}"), "331");
        this.command(&format!("PASS {pass}"), expected);
        this
    }
    fn reply(&mut self, expected: &str) -> String {
        let mut line = String::new();
        self.0.read_line(&mut line).unwrap();
        assert!(
            line.starts_with(expected),
            "expected {expected}, received {line}"
        );
        line
    }
    fn command(&mut self, cmd: &str, expected: &str) -> String {
        write!(self.0.get_mut(), "{cmd}\r\n").unwrap();
        self.reply(expected)
    }
    fn passive(&mut self) -> SocketAddr {
        let reply = self.command("PASV", "227");
        let (_, tail) = reply.split_once('(').unwrap();
        let fields = tail
            .split_once(')')
            .unwrap()
            .0
            .split(',')
            .map(|v| v.parse::<u8>().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(fields.len(), 6);
        assert_eq!(&fields[..4], &[127, 0, 0, 1]);
        let port = u16::from_be_bytes([fields[4], fields[5]]);
        assert!(port >= 49152);
        SocketAddr::from((Ipv4Addr::LOCALHOST, port))
    }
    fn transfer(&mut self, cmd: &str, upload: &[u8]) -> Vec<u8> {
        let mut data = socket(self.passive()).unwrap();
        self.command(cmd, "150");
        if !upload.is_empty() {
            data.write_all(upload).unwrap();
            data.shutdown(Shutdown::Write).unwrap();
        }
        let mut bytes = Vec::new();
        data.read_to_end(&mut bytes).unwrap();
        self.reply("226");
        bytes
    }
    fn closed(&mut self) {
        match self.0.read(&mut [0; 1]) {
            Ok(0) => {}
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted
                ) => {}
            result => panic!("expected connection closed: {result:?}"),
        }
    }
}

#[cfg(test)]
fn user(name: &str, pass: &str, root: &Path) -> User {
    User {
        user: name.into(),
        pass: pass.into(),
        dir: root.to_str().unwrap().into(),
    }
}

#[test]
fn account_changes_revoke_all_matching_sessions_and_close_unused_passive_listeners() -> Result<()> {
    let home = tempfile::tempdir()?;
    let root = home.path().to_path_buf();
    let password = Arc::new(Mutex::new(Some("one")));
    let state = password.clone();
    let accounts: Accounts = Arc::new(move || {
        let mut rows = vec![user("other", "another", &root)];
        if let Some(pass) = *state.lock().unwrap() {
            rows.push(user("alice", pass, &root));
        }
        Ok(rows)
    });
    let mut server = Server::start(local(), accounts.clone())?;
    assert!(server.running());
    assert!(Server::start(server.address, accounts.clone()).is_err());
    Client::login(&server, "anonymous", "anonymous", "530");
    let mut first = Client::login(&server, "alice", "one", "230");
    let mut other = Client::login(&server, "other", "another", "230");
    *password.lock().unwrap() = Some("two");
    Client::login(&server, "alice", "one", "530");
    let mut second = Client::login(&server, "alice", "two", "230");
    let mut upload = socket(first.passive())?;
    first.command("STOR partial", "150");
    upload.write_all(b"partial transfer")?;
    let unused = second.passive();
    *password.lock().unwrap() = None;
    server.disconnect("alice")?;
    first.closed();
    Client(BufReader::new(upload)).closed();
    second.closed();
    assert!(socket(unused).is_err());
    Client::login(&server, "alice", "two", "530");
    other.command("NOOP", "200");
    let other_data = other.passive();
    server.stop()?;
    assert!(!server.running());
    other.closed();
    assert!(socket(other_data).is_err());
    server.stop()?;
    let mut reopened = Server::start(server.address, accounts)?;
    reopened.stop()
}

#[test]
fn passive_transfer_uses_the_authenticated_directory() -> Result<()> {
    let root = tempfile::tempdir()?;
    let dir = root.path().join(r"alice\site");
    fs::create_dir_all(root.path().join("alice/site"))?;
    fs::create_dir(&dir)?;
    fs::write(root.path().join("outside"), "not shared")?;
    symlink("..", dir.join("escape"))?;
    let home = dir.clone();
    let mut server = Server::start(
        local(),
        Arc::new(move || Ok(vec![user("alice", "demo", &home)])),
    )?;
    let mut client = Client::login(&server, "alice", "demo", "230");
    client.command("TYPE I", "200");
    let payload = b"transfer test\r\n\0";
    client.transfer("STOR uploaded", payload);
    assert_eq!(fs::read(dir.join("uploaded"))?, payload);
    let list = String::from_utf8(client.transfer("LIST", &[])).unwrap();
    assert!(list.contains("uploaded"));
    assert!(!list.contains("outside"));
    assert_eq!(client.transfer("RETR uploaded", &[]), payload);
    client.command("CWD escape", "5");
    assert_eq!(fs::read(root.path().join("outside"))?, b"not shared");
    server.stop()
}

#[test]
fn unreadable_accounts_do_not_fall_back_to_anonymous_login() -> Result<()> {
    let mut server = Server::start(local(), Arc::new(|| Err(Error::new("test", "unavailable"))))?;
    Client::login(&server, "anonymous", "demo", "530");
    server.stop()
}

#[test]
fn late_drain_cannot_report_a_successful_start() -> Result<()> {
    let (commands, _receiver) = channel::unbounded_channel();
    let (resume, wait) = mpsc::channel();
    let (exited, done) = mpsc::channel();
    let worker = thread::spawn(move || {
        wait.recv().unwrap();
        exited.send(()).unwrap();
        Ok(())
    });
    let mut server = Server {
        address: local(),
        worker: Some(worker),
        done,
        commands,
        stopping: false,
    };
    let result = server.stop_for(Duration::from_millis(10));
    let start = server.ensure_started();
    resume.send(()).unwrap();
    server.stop()?;
    assert_eq!(result.unwrap_err().code, "ftpStopping");
    assert_eq!(start.unwrap_err().code, "ftpStopping");
    assert!(!server.running());
    Ok(())
}
