//! Authenticated readiness and a private, unlinked Redis configuration.
use flyenv_shared::{Error, Result};
use std::{
    fs::File,
    io::{self, BufRead, BufReader, Read, Seek, Write},
    net::{SocketAddr, TcpStream},
    path::Path,
    time::Duration,
};

pub(super) struct Password(Vec<u8>);
fn invalid() -> Error {
    Error::new("argument", "Invalid Redis requirepass value")
}

impl Password {
    pub(super) fn as_text(&self) -> Result<&str> {
        std::str::from_utf8(&self.0).map_err(|_| {
            Error::new(
                "commanderAuth",
                "Redis Commander requires a UTF-8 Redis password",
            )
        })
    }
    pub fn parse(value: &str) -> Result<Option<Self>> {
        if value.is_empty() {
            return Err(invalid());
        }
        let bytes = value.as_bytes();
        let mut out = Vec::new();
        let quote = bytes.first().copied().filter(|b| matches!(b, b'\'' | b'"'));
        let mut pos = usize::from(quote.is_some());
        let mut closed = quote.is_none();
        while pos < bytes.len() {
            let b = bytes[pos];
            pos += 1;
            if Some(b) == quote {
                if pos != bytes.len() {
                    return Err(invalid());
                }
                closed = true;
                break;
            }
            if quote == Some(b'"') && b == b'\\' {
                let esc = *bytes.get(pos).ok_or_else(invalid)?;
                pos += 1;
                let value = match esc {
                    b'x' => {
                        let a = *bytes.get(pos).ok_or_else(invalid)?;
                        let b = *bytes.get(pos + 1).ok_or_else(invalid)?;
                        let high = char::from(a).to_digit(16).ok_or_else(invalid)?;
                        let low = char::from(b).to_digit(16).ok_or_else(invalid)?;
                        pos += 2;
                        (16 * high + low) as u8
                    }
                    b'n' => b'\n',
                    b'r' => b'\r',
                    b't' => b'\t',
                    b'b' => 8,
                    b'a' => 7,
                    other => other,
                };
                out.push(value);
            } else if quote == Some(b'\'') && b == b'\\' && bytes.get(pos) == Some(&b'\'') {
                out.push(b'\'');
                pos += 1;
            } else {
                if quote.is_none() && (b.is_ascii_whitespace() || matches!(b, b'\'' | b'"')) {
                    return Err(invalid());
                }
                out.push(b);
            }
            if out.len() > 512 {
                return Err(invalid());
            }
        }
        if !closed || out.contains(&0) {
            return Err(invalid());
        }
        Ok((!out.is_empty()).then_some(Self(out)))
    }

    fn write_config(&self, writer: &mut impl Write) -> io::Result<()> {
        writer.write_all(b"requirepass \"")?;
        for b in &self.0 {
            write!(writer, "\\x{b:02x}")?;
        }
        writer.write_all(b"\"\n")?;
        writer.flush()
    }

    pub fn private_config(&self, directory: &Path) -> io::Result<File> {
        let mut file = tempfile::tempfile_in(directory)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            // Linux's anonymous temporary file can inherit a broader default mode.
            file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
        }
        self.write_config(&mut file)?;
        file.rewind()?;
        Ok(file)
    }
}

fn command<S: Read + Write>(reader: &mut BufReader<S>, args: &[&[u8]]) -> io::Result<()> {
    let out = reader.get_mut();
    write!(out, "*{}\r\n", args.len())?;
    for arg in args {
        write!(out, "${}\r\n", arg.len())?;
        out.write_all(arg)?;
        out.write_all(b"\r\n")?;
    }
    out.flush()
}

fn response_line<S: Read>(reader: &mut BufReader<S>) -> io::Result<Vec<u8>> {
    let mut line = Vec::new();
    reader.take(80).read_until(b'\n', &mut line)?;
    if !line.ends_with(b"\r\n") {
        return Err(io::Error::other("Invalid Redis readiness response"));
    }
    line.truncate(line.len() - 2);
    Ok(line)
}

fn verify<S: Read + Write>(socket: S, pid: u32, auth: Option<&Password>) -> io::Result<bool> {
    let mut reader = BufReader::new(socket);
    if let Some(auth) = auth {
        command(&mut reader, &[b"AUTH", &auth.0])?;
        if response_line(&mut reader)? != b"+OK" {
            return Ok(false);
        }
    }
    command(&mut reader, &[b"PING"])?;
    if response_line(&mut reader)? != b"+PONG" {
        return Ok(false);
    }
    command(&mut reader, &[b"INFO", b"server"])?;
    let length = response_line(&mut reader)?;
    let size = std::str::from_utf8(&length)
        .ok()
        .and_then(|v| v.strip_prefix('$'))
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|n| *n <= 65536);
    let Some(size) = size else {
        return Ok(false);
    };
    let mut body = vec![0; size];
    reader.read_exact(&mut body)?;
    let expected = format!("process_id:{pid}");
    Ok(std::str::from_utf8(&body).is_ok_and(|s| s.lines().any(|l| l == expected)))
}

pub(super) struct Readiness(tempfile::TempDir);
impl Readiness {
    pub fn new() -> io::Result<Self> {
        #[cfg(unix)]
        {
            use std::{fs::Permissions, os::unix::fs::PermissionsExt};
            // A short private name also fits the platform Unix socket address.
            tempfile::Builder::new()
                .prefix("flyenv-r-")
                .permissions(Permissions::from_mode(0o700))
                .tempdir_in("/tmp")
                .map(Self)
        }
        #[cfg(not(unix))]
        {
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "Unix supervision required",
            ))
        }
    }
    pub fn receipt(&self) -> std::path::PathBuf {
        self.0.path().join("child.pid")
    }
    pub fn socket(&self) -> std::path::PathBuf {
        self.0.path().join("redis.sock")
    }
    pub fn ready(&self, address: SocketAddr, pid: u32, auth: Option<&Password>) -> bool {
        if std::fs::read_to_string(self.receipt())
            .ok()
            .and_then(|v| v.trim().parse::<u32>().ok())
            != Some(pid)
        {
            return false;
        }
        self.connect(address, pid, auth).unwrap_or(false)
    }
    fn connect(&self, address: SocketAddr, pid: u32, auth: Option<&Password>) -> io::Result<bool> {
        let timeout = Some(Duration::from_millis(200));
        if auth.is_some() {
            #[cfg(unix)]
            {
                use std::os::unix::{
                    fs::{FileTypeExt, PermissionsExt},
                    net::UnixStream,
                };
                let path = self.socket();
                let metadata = std::fs::symlink_metadata(&path)?;
                if !metadata.file_type().is_socket() || metadata.permissions().mode() & 0o077 != 0 {
                    return Ok(false);
                }
                let stream = UnixStream::connect(path)?;
                if flyenv_platform::process::local_peer_pid(&stream)? != pid {
                    return Ok(false);
                }
                stream.set_read_timeout(timeout)?;
                stream.set_write_timeout(timeout)?;
                return verify(stream, pid, auth);
            }
            #[cfg(not(unix))]
            {
                return Ok(false);
            }
        }
        let stream = TcpStream::connect_timeout(&address, Duration::from_millis(150))?;
        stream.set_read_timeout(timeout)?;
        stream.set_write_timeout(timeout)?;
        verify(stream, pid, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct ShortWriter {
        data: Vec<u8>,
        budget: usize,
        flush_fails: bool,
    }
    impl Write for ShortWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let n = buf.len().min(2).min(self.budget);
            self.data.extend_from_slice(&buf[..n]);
            self.budget -= n;
            Ok(n)
        }
        fn flush(&mut self) -> io::Result<()> {
            if self.flush_fails {
                Err(io::Error::other("injected flush failure"))
            } else {
                Ok(())
            }
        }
    }
    #[test]
    fn private_config_handles_short_writes_and_does_not_publish_failures() {
        let password = Password::parse(r#""a \x23\\\"""#).unwrap().unwrap();
        assert_eq!(password.0, b"a #\\\"");
        let mut good = ShortWriter {
            data: vec![],
            budget: 512,
            flush_fails: false,
        };
        password.write_config(&mut good).unwrap();
        assert_eq!(
            good.data,
            br#"requirepass "\x61\x20\x23\x5c\x22"
"#
        );
        let mut short = ShortWriter {
            data: vec![],
            budget: 15,
            flush_fails: false,
        };
        assert_eq!(
            password.write_config(&mut short).unwrap_err().kind(),
            io::ErrorKind::WriteZero
        );
        let mut bad_flush = ShortWriter {
            data: vec![],
            budget: 512,
            flush_fails: true,
        };
        assert!(password.write_config(&mut bad_flush).is_err());
        let root = tempfile::tempdir().unwrap();
        let mut file = password.private_config(root.path()).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::{MetadataExt, PermissionsExt};
            assert_eq!(file.metadata().unwrap().permissions().mode() & 0o077, 0);
            assert_eq!(file.metadata().unwrap().nlink(), 0);
            assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
        }
        let mut contents = Vec::new();
        file.read_to_end(&mut contents).unwrap();
        assert_eq!(contents, good.data);
        assert!(Password::parse("").is_err());
        assert!(Password::parse(r#""unfinished"#).is_err());
        assert!(Password::parse(r#""a\x00b""#).is_err());
        assert!(Password::parse(&"x".repeat(513)).is_err());
        assert!(Password::parse(r#""""#).unwrap().is_none());
    }

    #[test]
    fn an_unrelated_responding_pid_is_not_ready() {
        use std::net::TcpListener;
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let address = listener.local_addr().unwrap();
        let worker = std::thread::spawn(move || {
            let (socket, _) = listener.accept().unwrap();
            let mut stream = BufReader::new(socket);
            let mut ping = [0; 14];
            stream.read_exact(&mut ping).unwrap();
            assert_eq!(&ping, b"*1\r\n$4\r\nPING\r\n");
            stream.get_mut().write_all(b"+PONG\r\n").unwrap();
            let mut info = [0; 26];
            stream.read_exact(&mut info).unwrap();
            assert_eq!(&info, b"*2\r\n$4\r\nINFO\r\n$6\r\nserver\r\n");
            stream
                .get_mut()
                .write_all(b"$17\r\nprocess_id:1010\r\n\r\n")
                .unwrap();
        });
        let proof = Readiness::new().unwrap();
        std::fs::write(proof.receipt(), "1011").unwrap();
        assert!(!proof.ready(address, 1011, None));
        worker.join().unwrap();
    }
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[test]
    fn kernel_peer_mismatch_rejects_before_sending_auth() {
        use std::os::unix::{fs::PermissionsExt, net::UnixListener};
        let proof = Readiness::new().unwrap();
        let root = proof.0.path().to_owned();
        assert_eq!(
            std::fs::metadata(&root).unwrap().permissions().mode() & 0o777,
            0o700
        );
        let listener = UnixListener::bind(proof.socket()).unwrap();
        std::fs::set_permissions(proof.socket(), std::fs::Permissions::from_mode(0o600)).unwrap();
        let other = std::process::id() + 1;
        std::fs::write(proof.receipt(), other.to_string()).unwrap();
        let secret = Password::parse("fixture").unwrap().unwrap();
        assert!(!proof.ready("127.0.0.1:1".parse().unwrap(), other, Some(&secret)));
        let (mut socket, _) = listener.accept().unwrap();
        let mut byte = [0];
        assert_eq!(socket.read(&mut byte).unwrap(), 0);
        drop(proof);
        assert!(!root.exists());
    }
}
