//! Helper v50. Its Go reader accepts one JSON object and closes after replying.
//! The request body (including the ordinary user's file snapshots) stays local.
use super::{unavailable, uncertain};
use flyenv_shared::{Error, Result};
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2_11::Sha256;
use socket2::{Domain, SockAddr, Socket, Type};
use std::{
    fs::File,
    io::{self, Read, Write},
    os::{
        fd::{AsRawFd, OwnedFd},
        unix::{
            fs::{FileTypeExt, MetadataExt, OpenOptionsExt},
            net::UnixStream,
        },
    },
    path::PathBuf,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use zeroize::Zeroizing;

const VERSION: u16 = 50;
const LIMIT: usize = 1024 * 1024;
const CHECK: Duration = Duration::from_secs(3);
const REQUEST: Duration = Duration::from_secs(125);

pub(super) struct Endpoint {
    socket: PathBuf,
    key: PathBuf,
    account: u32,
    owner: u32,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Action {
    Start,
    Stop,
    Refresh,
}

#[derive(Clone, Copy)]
enum Call {
    Version,
    Health,
    Mutation(Action),
}

impl Action {
    fn function(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Stop => "stop",
            Self::Refresh => "refreshUsers",
        }
    }
}

// Declaration order matches encoding/json's object-key sorting.
#[derive(Serialize)]
pub(super) struct Input<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) bin: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) config: Option<&'a str>,
    pub(super) users: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Request<'a> {
    key: String,
    module: &'static str,
    function: &'static str,
    args: &'a [Input<'a>],
    ts: u64,
    nonce: String,
    client_pid: u32,
    client_exe: String,
    sig: String,
}

#[derive(Deserialize)]
struct Reply {
    key: String,
    code: i32,
    data: Option<Value>,
    msg: Option<String>,
}

fn invalid() -> Error {
    Error::new(
        "helperInput",
        "Invalid or oversized Pure-FTPd Helper request",
    )
}

fn random_id() -> Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| unavailable())?;
    Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
}

impl<'a> Request<'a> {
    fn signed(
        secret: &[u8; 32],
        call: Call,
        args: &'a [Input<'a>],
    ) -> Result<(String, Zeroizing<Vec<u8>>)> {
        let (module, function) = match call {
            Call::Version => ("helper", "version"),
            Call::Health => ("helper", "health"),
            Call::Mutation(action) => ("ftp", action.function()),
        };
        let mut request = Self {
            key: random_id()?,
            module,
            function,
            args,
            ts: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|_| unavailable())?
                .as_millis() as u64,
            nonce: random_id()?,
            client_pid: std::process::id(),
            client_exe: std::env::current_exe()?
                .into_os_string()
                .into_string()
                .map_err(|_| unavailable())?,
            sig: String::new(),
        };
        if request.client_exe.len() > 4096 {
            return Err(invalid());
        }
        request.sig = request.signature(secret)?;
        let bytes = Zeroizing::new(serde_json::to_vec(&request).map_err(|_| invalid())?);
        if bytes.len() > LIMIT {
            return Err(invalid());
        }
        Ok((request.key, bytes))
    }

    fn signature(&self, secret: &[u8; 32]) -> Result<String> {
        let mut mac = Hmac::<Sha256>::new_from_slice(secret).map_err(|_| unavailable())?;
        mac.update(format!("{}|{}|{}|", self.key, self.module, self.function).as_bytes());
        let args = Zeroizing::new(serde_json::to_string(self.args).map_err(|_| invalid())?);
        // Only the signature uses Go's HTML and line-separator escaping.
        let mut start = 0;
        for (i, ch) in args.char_indices() {
            let escaped = match ch {
                '<' => br"\u003c",
                '>' => br"\u003e",
                '&' => br"\u0026",
                '\u{2028}' => br"\u2028",
                '\u{2029}' => br"\u2029",
                _ => continue,
            };
            mac.update(&args.as_bytes()[start..i]);
            mac.update(escaped);
            start = i + ch.len_utf8();
        }
        mac.update(&args.as_bytes()[start..]);
        mac.update(
            format!(
                "|{}|{}|{}|{}",
                self.ts, self.nonce, self.client_pid, self.client_exe
            )
            .as_bytes(),
        );
        let mut hex = String::with_capacity(64);
        for b in mac.finalize().into_bytes() {
            use std::fmt::Write;
            write!(hex, "{b:02x}").map_err(|_| unavailable())?;
        }
        Ok(hex)
    }
}

impl Endpoint {
    pub(super) fn system() -> Self {
        Self {
            socket: "/private/var/run/flyenv-helper/helper.sock".into(),
            key: "/Library/Application Support/FlyEnv/Helper/client.key".into(),
            // SAFETY: getuid has no arguments or failure mode.
            account: unsafe { libc::getuid() },
            owner: 0,
        }
    }

    #[cfg(test)]
    pub(super) fn fixture(directory: &std::path::Path) -> Self {
        // SAFETY: getuid has no arguments or failure mode.
        let account = unsafe { libc::getuid() };
        Self {
            socket: directory.join("peer.sock"),
            key: directory.join("fixture.key"),
            account,
            owner: account,
        }
    }

    fn secret(&self) -> Result<Zeroizing<[u8; 32]>> {
        let mut file = File::options()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW_ANY | libc::O_NONBLOCK | libc::O_CLOEXEC)
            .open(&self.key)
            .map_err(|_| unavailable())?;
        let meta = file.metadata().map_err(|_| unavailable())?;
        if !meta.is_file()
            || meta.uid() != self.owner
            || meta.nlink() != 1
            || meta.mode() & 0o777 != 0o600
            || meta.len() != 32
        {
            return Err(unavailable());
        }
        let mut secret = Zeroizing::new([0; 32]);
        file.read_exact(&mut *secret).map_err(|_| unavailable())?;
        if file.read(&mut [0u8; 1]).map_err(|_| unavailable())? != 0 {
            return Err(unavailable());
        }
        Ok(secret)
    }

    fn connect(&self) -> Result<(UnixStream, u32)> {
        let meta = self.socket.symlink_metadata()?;
        if !meta.file_type().is_socket()
            || self.socket.canonicalize()? != self.socket
            || meta.uid() != self.account
            || meta.mode() & 0o777 != 0o600
        {
            return Err(unavailable());
        }
        let socket = Socket::new(Domain::UNIX, Type::STREAM, None)?;
        socket.connect_timeout(&SockAddr::unix(&self.socket)?, CHECK)?;
        let stream = UnixStream::from(OwnedFd::from(socket));
        let (mut uid, mut gid) = (0, 0);
        // SAFETY: connected socket remains open and both output pointers are writable.
        let rc = unsafe { libc::getpeereid(stream.as_raw_fd(), &mut uid, &mut gid) };
        if rc != 0 || uid != self.owner {
            return Err(unavailable());
        }
        let pid = flyenv_platform::process::local_peer_pid(&stream)?;
        if pid == 0 {
            return Err(unavailable());
        }
        Ok((stream, pid))
    }

    fn call(
        &self,
        secret: &[u8; 32],
        call: Call,
        args: &[Input<'_>],
        expected: Option<u32>,
    ) -> Result<(u32, Value)> {
        let dispatched = matches!(call, Call::Mutation(_));
        let (mut stream, pid) = self.connect().map_err(|_| unavailable())?;
        if expected.is_some_and(|wanted| wanted != pid) {
            return Err(unavailable());
        }
        let (key, bytes) = Request::signed(secret, call, args)?;
        if matches!(call, Call::Mutation(Action::Start)) {
            flyenv_platform::command::check_active()?;
        }
        let timeout = if dispatched { REQUEST } else { CHECK };
        // After the first write, losing the reply cannot rule out a live job.
        let unconfirmed = || {
            if dispatched {
                uncertain()
            } else {
                unavailable()
            }
        };
        let mut sent = false;
        let reply = exchange(&mut stream, &bytes, timeout, &mut sent)
            .map_err(|_| if sent { unconfirmed() } else { unavailable() })?;
        if reply.key != key {
            return Err(unconfirmed());
        }
        match (reply.code, reply.data, reply.msg) {
            (0, Some(data), None) => Ok((pid, data)),
            // Both darwin_ftp.go conflicts precede creation of a new job.
            (1, None, Some(msg))
                if matches!(call, Call::Mutation(Action::Start))
                    && (msg == "FTP is already managed; stop before starting"
                        || msg.starts_with("FTP job already exists;")) =>
            {
                Err(Error::new(
                    "helperConflict",
                    "A managed FTP job already exists. Check it before starting another.",
                ))
            }
            // v50 unix_ftp.go and darwinFTPBinary reject these inputs before
            // beginDarwinFTPJob writes its intent. Never adopt a later job.
            (1, None, Some(msg))
                if matches!(call, Call::Mutation(Action::Start))
                    && (matches!(
                        msg.as_str(),
                        "expected bounded FTP configuration"
                            | "invalid FTP configuration line"
                            | "invalid FTP users"
                            | "invalid or duplicate FTP account"
                            | "expected pure-ftpd executable"
                            | "expected pure-pw executable"
                            | "unexpected FTP executable target"
                            | "FTP executable must be bounded regular executable"
                            | "FTP requires executable Mach-O"
                            | "FTP requires executable Mach-O, not script"
                    ) || msg.starts_with("duplicate FTP option: ")
                        || msg.starts_with("unsupported or invalid root FTP option: ")) =>
            {
                Err(invalid())
            }
            (1, None, Some(_)) if dispatched => Err(Error::new(
                "helperRejected",
                "The Helper rejected the FTP operation or could not finish it. Check the managed FTP service.",
            )),
            _ => Err(unconfirmed()),
        }
    }

    pub(super) fn execute(&self, action: Action, args: &[Input<'_>]) -> Result<Value> {
        if let Some(input) = args.first() {
            if input.users.len() > LIMIT || input.config.is_some_and(|c| c.len() > LIMIT) {
                return Err(invalid());
            }
            let snapshot = Input {
                bin: None,
                config: input.config,
                users: input.users,
            };
            let json = Zeroizing::new(serde_json::to_vec(&snapshot).map_err(|_| invalid())?);
            if json.len() > LIMIT - 8192 {
                return Err(invalid());
            }
        }
        let secret = self.secret()?;
        let (pid, version) = self.call(&secret, Call::Version, &[], None)?;
        if version != VERSION {
            return Err(unavailable());
        }
        let (_, health) = self.call(&secret, Call::Health, &[], Some(pid))?;
        if health["healthy"] != true
            || health["version"] != VERSION
            || health["policyVersion"] != VERSION
            || health["policyUID"] != self.account
            || health["pid"] != pid
        {
            return Err(unavailable());
        }
        Ok(self
            .call(&secret, Call::Mutation(action), args, Some(pid))?
            .1)
    }
}

// A closing Darwin peer can make setsockopt(SO_RCVTIMEO) return EINVAL
// even with a complete reply queued. Poll to the same deadline through EOF.
fn ready(stream: &UnixStream, events: libc::c_short, deadline: Instant) -> io::Result<()> {
    let mut fd = libc::pollfd {
        fd: stream.as_raw_fd(),
        events,
        revents: 0,
    };
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        let millis = remaining.as_millis().clamp(1, i32::MAX as u128) as i32;
        // SAFETY: fd describes one valid socket borrowed throughout poll.
        let n = unsafe { libc::poll(&mut fd, 1, millis) };
        if n > 0 {
            return Ok(());
        }
        if n < 0 {
            let error = io::Error::last_os_error();
            if error.kind() != io::ErrorKind::Interrupted {
                return Err(error);
            }
        }
    }
}

fn transfer(
    stream: &mut UnixStream,
    events: libc::c_short,
    deadline: Instant,
    mut op: impl FnMut(&mut UnixStream) -> io::Result<usize>,
) -> io::Result<usize> {
    loop {
        ready(stream, events, deadline)?;
        match op(stream) {
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock
                ) =>
            {
                continue;
            }
            result => return result,
        }
    }
}

fn exchange(
    stream: &mut UnixStream,
    mut request: &[u8],
    timeout: Duration,
    sent: &mut bool,
) -> io::Result<Reply> {
    let deadline = Instant::now() + timeout;
    stream.set_nonblocking(true)?;
    while !request.is_empty() {
        let n = transfer(stream, libc::POLLOUT, deadline, |s| s.write(request))?;
        if n == 0 {
            return Err(io::ErrorKind::WriteZero.into());
        }
        *sent = true;
        request = &request[n..];
    }
    let mut response = Zeroizing::new(Vec::new());
    let mut buffer = [0; 4096];
    loop {
        let n = transfer(stream, libc::POLLIN, deadline, |s| s.read(&mut buffer))?;
        if n == 0 {
            break;
        }
        if response.len() + n > 2 * LIMIT {
            return Err(io::ErrorKind::InvalidData.into());
        }
        response.extend_from_slice(&buffer[..n]);
    }
    serde_json::from_slice(&response).map_err(|_| io::ErrorKind::InvalidData.into())
}

#[test]
fn canonical_signature_matches_v50_go_encoding() -> Result<()> {
    let request = Request {
        key: "test-key".into(),
        module: "ftp",
        function: "start",
        args: &[Input {
            users: "foo\nbar&<>\u{2028}\u{2029}",
            config: Some("Bind 127.0.0.1,2121"),
            bin: Some("/fixture/pure-ftpd"),
        }],
        ts: 1_735_000_000_000,
        nonce: "fixture-nonce".into(),
        client_pid: 321,
        client_exe: "/fixture/FlyEnv".into(),
        sig: String::new(),
    };
    assert_eq!(
        request.signature(&[0; 32])?,
        "03de91be1edaf8e64b39c81e71c6d7d5b9ffd2d106dfd80fb1ceb3b964b1606a"
    );
    Ok(())
}

#[test]
fn deadline_distinguishes_unsent_and_unacknowledged() -> io::Result<()> {
    let (mut stream, _peer) = UnixStream::pair()?;
    for (timeout, expected) in [(Duration::ZERO, false), (Duration::from_millis(50), true)] {
        let mut sent = false;
        assert!(matches!(
            exchange(&mut stream, b"{}", timeout, &mut sent),
            Err(e) if e.kind() == io::ErrorKind::TimedOut
        ));
        assert_eq!(sent, expected);
    }
    Ok(())
}
