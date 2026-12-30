//! Original FlyEnv Unix Helper. Never replay a possibly dispatched operation.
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

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub mod low_port;
pub mod maintenance;

type Channels<'a> = Option<&'a [std::os::fd::BorrowedFd<'a>]>;

const LIMIT: usize = 1024 * 1024;
const CHECK: Duration = Duration::from_secs(3);
const REQUEST: Duration = Duration::from_secs(if cfg!(target_os = "macos") { 125 } else { 30 });

pub struct Endpoint {
    socket: PathBuf,
    key: PathBuf,
    account: u32,
    owner: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Request<'a, T: Serialize> {
    key: String,
    module: &'static str,
    function: &'static str,
    args: &'a [T],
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

fn unavailable() -> Error {
    Error::new(
        "helperUnavailable",
        "FlyEnv Helper authorization or connection unavailable",
    )
}
fn invalid() -> Error {
    Error::new("helperInput", "Invalid or oversized Helper request")
}

fn random_id() -> Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| unavailable())?;
    Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
}

impl<'a, T: Serialize> Request<'a, T> {
    fn signed(
        secret: &[u8; 32],
        module: &'static str,
        function: &'static str,
        args: &'a [T],
    ) -> Result<(String, Zeroizing<Vec<u8>>)> {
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
    pub fn system() -> Self {
        Self {
            #[cfg(target_os = "linux")]
            socket: "/run/flyenv-helper/helper.sock".into(),
            #[cfg(target_os = "linux")]
            key: "/etc/flyenv-helper/client.key".into(),
            #[cfg(target_os = "macos")]
            socket: "/private/var/run/flyenv-helper/helper.sock".into(),
            #[cfg(target_os = "macos")]
            key: "/Library/Application Support/FlyEnv/Helper/client.key".into(),
            // SAFETY: getuid has no arguments or failure mode.
            account: unsafe { libc::getuid() },
            owner: 0,
        }
    }

    #[doc(hidden)]
    pub fn fixture(directory: &std::path::Path) -> Self {
        // SAFETY: getuid has no arguments or failure mode.
        let account = unsafe { libc::getuid() };
        Self {
            socket: directory.join("peer.sock"),
            key: directory.join("fixture.key"),
            account,
            owner: account,
        }
    }

    /// Distinguish a clean first installation from an unreachable or
    /// unrecognized service. Never treat failed authentication as permission
    /// to replace a previously enrolled Helper.
    #[cfg(target_os = "macos")]
    pub fn installation_absent(&self) -> bool {
        [
            self.socket.clone(),
            self.key.clone(),
            self.key.with_file_name("policy.json"),
            self.key.with_file_name("flyenv-helper"),
            PathBuf::from("/Library/LaunchDaemons/com.flyenv.helper.plist"),
        ].iter().all(|path| matches!(path.symlink_metadata(), Err(err) if err.kind()==io::ErrorKind::NotFound))
    }

    fn secret(&self) -> Result<Zeroizing<[u8; 32]>> {
        #[cfg(target_os = "linux")]
        let nofollow = libc::O_NOFOLLOW;
        #[cfg(target_os = "macos")]
        let nofollow = libc::O_NOFOLLOW_ANY;
        let mut file = File::options()
            .read(true)
            .custom_flags(nofollow | libc::O_NONBLOCK | libc::O_CLOEXEC)
            .open(&self.key)
            .map_err(|e| {
                Error::new(
                    if e.kind() == io::ErrorKind::NotFound {
                        "helper_key_missing"
                    } else {
                        "helper_key_invalid"
                    },
                    "FlyEnv Helper key unavailable",
                )
            })?;
        #[cfg(target_os = "linux")]
        let key_mode = linux::key_mode(&file, self)?;
        #[cfg(target_os = "macos")]
        let key_mode = 0o600;
        let meta = file.metadata().map_err(|_| unavailable())?;
        if !meta.is_file()
            || meta.uid() != self.owner
            || meta.nlink() != 1
            || meta.mode() & 0o777 != key_mode
            || meta.len() != 32
        {
            return Err(Error::new(
                "helper_key_invalid",
                "Invalid FlyEnv Helper key",
            ));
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
        #[cfg(target_os = "linux")]
        linux::verify_peer(&stream, self.owner)?;
        #[cfg(target_os = "macos")]
        {
            let (mut uid, mut gid) = (0, 0);
            // SAFETY: connected socket remains open and both output pointers are writable.
            let rc = unsafe { libc::getpeereid(stream.as_raw_fd(), &mut uid, &mut gid) };
            if rc != 0 || uid != self.owner {
                return Err(unavailable());
            }
        }
        let pid = crate::process::local_peer_pid(&stream)?;
        if pid == 0 {
            return Err(unavailable());
        }
        Ok((stream, pid))
    }

    pub fn account(&self) -> u32 {
        self.account
    }
    pub fn call<T: Serialize>(
        &self,
        module: &'static str,
        function: &'static str,
        args: &[T],
        expected: Option<u32>,
    ) -> Result<(u32, Value)> {
        self.send(module, function, args, expected, module != "helper", None)
    }

    fn send<T: Serialize>(
        &self,
        module: &'static str,
        function: &'static str,
        args: &[T],
        expected: Option<u32>,
        retry_signature: bool,
        channels: Channels<'_>,
    ) -> Result<(u32, Value)> {
        let secret = self.secret().map_err(|e| {
            if module == "helper" {
                e
            } else {
                unavailable().with_cause_code(e.cause_code.unwrap_or(e.code))
            }
        })?;
        let (mut stream, pid) = self
            .connect()
            .map_err(|_| unavailable().with_cause_code("helper_pipe_unreachable"))?;
        if expected.is_some_and(|wanted| wanted != pid) {
            return Err(unavailable().with_cause_code("helper_health_invalid"));
        }
        let (key, bytes) = Request::signed(&secret, module, function, args)?;
        if (module == "ftp" && function == "start") || channels.is_some() {
            crate::command::check_active()?;
        }
        let timeout = if module == "helper" { CHECK } else { REQUEST };
        let mut sent = false;
        let unknown = || {
            if module == "helper" {
                Error::new(
                    "helper_execution_failed",
                    "Invalid helper response payload or key",
                )
            } else {
                Error::new("helperUncertain", "No confirmed Helper result")
            }
        };
        let reply = exchange(&mut stream, &bytes, timeout, &mut sent, channels).map_err(|e| {
            if !sent || (module == "helper" && e.kind() != io::ErrorKind::InvalidData) {
                unavailable().with_cause_code("helper_pipe_unreachable")
            } else {
                unknown()
            }
        })?;
        if reply.key != key {
            return Err(unknown());
        }
        match (reply.code, reply.data, reply.msg) {
            (0, Some(data), None) => Ok((pid, data)),
            // The Go server returns this exact error before dispatch. Reload
            // the key once, and never cross a service restart on this retry.
            (1, None, Some(msg)) if msg == "invalid signature" && module != "helper" => {
                if retry_signature {
                    self.send(module, function, args, Some(pid), false, channels)
                } else {
                    Err(unavailable().with_cause_code("helper_signature_invalid"))
                }
            }
            (1, None, Some(msg)) => Err(Error::new("helperRejected", msg)),
            _ => Err(unknown()),
        }
    }
    fn version(&self, versions: &[u64]) -> Result<(u32, Value)> {
        let (pid, version) = self
            .call::<Value>("helper", "version", &[], None)
            .map_err(|error| probe_error(error, false))?;
        if !version.as_u64().is_some_and(|v| versions.contains(&v)) {
            return Err(Error::new(
                "helper_version_mismatch",
                "Helper version does not match FlyEnv",
            ));
        }
        Ok((pid, version))
    }

    fn probe(&self, versions: &[u64]) -> Result<u32> {
        // AppHelperCheck on Linux validates the signed version reply only.
        #[cfg(target_os = "linux")]
        let result = self.version(versions);
        #[cfg(target_os = "macos")]
        let result = self.health(versions);
        result.map(|(pid, _)| pid)
    }

    /// Pin the next operation to the checked process. Only an unavailable
    /// helper can request installation. Invalid replies are execution errors.
    pub fn business_peer(&self, versions: &[u64]) -> Result<u32> {
        self.probe(versions).map_err(Self::business_error)
    }

    /// The site editor also needs the authenticated data-root binding.
    #[cfg(target_os = "macos")]
    pub fn business_health(&self, versions: &[u64]) -> Result<(u32, Value)> {
        self.health(versions).map_err(Self::business_error)
    }

    fn business_error(e: Error) -> Error {
        match e.code {
            // A health probe rejected by the roots policy must not ask the
            // user to reinstall. Fork Helper.routeUnavailableHelper excludes
            // this reason on Unix. Keep the rejection and its diagnostic.
            "helperUnavailable" | "helper_acl_invalid" => e,
            "helper_key_missing"
            | "helper_key_invalid"
            | "helper_signature_invalid"
            | "helper_version_mismatch"
            | "helper_health_invalid" => unavailable().with_cause_code(e.code),
            _ => Error::new(
                "helper_execution_failed",
                "Could not validate the FlyEnv Helper response",
            ),
        }
    }

    pub fn health(&self, versions: &[u64]) -> Result<(u32, Value)> {
        let (pid, version) = self.version(versions)?;
        let (_, health) = self
            .call::<Value>("helper", "health", &[], Some(pid))
            .map_err(|error| probe_error(error, true))?;
        if health["healthy"] != true
            || health["version"] != version
            || health["policyVersion"] != version
            || health["policyUID"] != self.account
            || health["pid"] != pid
        {
            return Err(Error::new(
                "helper_health_invalid",
                "FlyEnv Helper identity or policy mismatch",
            ));
        }
        Ok((pid, health))
    }
}
fn probe_error(error: Error, health: bool) -> Error {
    if error.code != "helperRejected" {
        return error;
    }
    let diagnostic = error.message.to_ascii_lowercase();
    let code = if diagnostic.contains("signature") {
        "helper_signature_invalid"
    } else if health {
        "helper_health_invalid"
    } else if ["allow-roots", "trusted roots", "allowed roots"]
        .iter()
        .any(|needle| diagnostic.contains(needle))
    {
        "helper_acl_invalid"
    } else {
        "helper_execution_failed"
    };
    Error::new(code, error.message)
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
    channels: Channels<'_>,
) -> io::Result<Reply> {
    #[cfg(not(target_os = "linux"))]
    let _ = channels;
    #[cfg(target_os = "linux")]
    let mut channels = channels;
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
        #[cfg(target_os = "linux")]
        if response.is_empty() && &buffer[..n] == b"F" {
            let files = channels.take().ok_or(io::ErrorKind::InvalidData)?;
            low_port::transfer_files(stream, files, deadline)?;
            continue;
        }
        if response.len() + n > 2 * LIMIT {
            return Err(io::ErrorKind::InvalidData.into());
        }
        response.extend_from_slice(&buffer[..n]);
    }
    if response.is_empty() {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    serde_json::from_slice(&response).map_err(|_| io::ErrorKind::InvalidData.into())
}

#[test]
fn canonical_signature_matches_v50_go_encoding() -> Result<()> {
    let request = Request {
        key: "test-key".into(),
        module: "ftp",
        function: "start",
        args: &[std::collections::BTreeMap::from([
            ("users", "foo\nbar&<>\u{2028}\u{2029}"),
            ("config", "Bind 127.0.0.1,2121"),
            ("bin", "/fixture/pure-ftpd"),
        ])],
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
            exchange(&mut stream, b"{}", timeout, &mut sent, None),
            Err(e) if e.kind() == io::ErrorKind::TimedOut
        ));
        assert_eq!(sent, expected);
    }
    Ok(())
}
