//! A child owned by this process. On Unix the inherited pipe also closes
//! after abrupt host death, so the supervisor can signal its own child.
use crate::command::{check_active, command_output};
use std::{
    ffi::OsString,
    fs::File,
    io,
    path::Path,
    process::{Child, Command, ExitStatus, Stdio},
};

#[derive(Clone, Copy)]
pub enum StopSignal {
    Quit,
    Term,
}

#[cfg(unix)]
const SUPERVISOR: &str = r#"
signal=$1
input=$2
receipt=$3
shift 3
if [ -n "$input" ]; then
  "$@" <&1 >/dev/null &
else
  "$@" </dev/null >/dev/null &
fi
service=$!
exec 1>/dev/null
if [ -n "$receipt" ]; then
  printf '%s\n' "$service" > "$receipt" || { kill -s "$signal" "$service"; wait "$service"; exit 1; }
fi
exec 3<&0
( IFS= read -r ignored <&3; kill -s "$signal" "$service" 2>/dev/null ) &
watcher=$!
wait "$service"
code=$?
kill "$watcher" 2>/dev/null
wait "$watcher" 2>/dev/null
exit "$code"
"#;

/// Kernel identity of the peer on a private, already-connected Unix socket.
#[cfg(unix)]
pub fn local_peer_pid(stream: &std::os::unix::net::UnixStream) -> io::Result<u32> {
    use std::os::fd::AsRawFd;
    #[cfg(target_os = "macos")]
    let (level, option, mut value) = (libc::SOL_LOCAL, libc::LOCAL_PEERPID, 0 as libc::pid_t);
    #[cfg(target_os = "linux")]
    let (level, option, mut value) = (
        libc::SOL_SOCKET,
        libc::SO_PEERCRED,
        libc::ucred {
            pid: 0,
            uid: 0,
            gid: 0,
        },
    );
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        let mut size = std::mem::size_of_val(&value) as libc::socklen_t;
        // SAFETY: the kernel receives the exact-sized writable object for this socket option.
        let rc = unsafe {
            libc::getsockopt(
                stream.as_raw_fd(),
                level,
                option,
                std::ptr::from_mut(&mut value).cast(),
                &mut size,
            )
        };
        if rc != 0 {
            return Err(io::Error::last_os_error());
        }
        #[cfg(target_os = "macos")]
        let pid = value;
        #[cfg(target_os = "linux")]
        let pid = value.pid;
        u32::try_from(pid).map_err(|_| io::Error::other("Invalid peer PID"))
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = stream.as_raw_fd();
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Unix peer PID unavailable",
        ))
    }
}

pub struct OwnedProcess(Child);

impl OwnedProcess {
    pub fn start(
        executable: &Path,
        arguments: &[OsString],
        directory: &Path,
        stderr: File,
        stop: StopSignal,
    ) -> io::Result<Self> {
        Self::start_with_config(executable, arguments, directory, stderr, stop, None, None)
    }

    /// Pass private configuration to a Unix service using an already-open file.
    pub fn start_with_config(
        executable: &Path,
        arguments: &[OsString],
        directory: &Path,
        stderr: File,
        stop: StopSignal,
        config: Option<&File>,
        pid_receipt: Option<&Path>,
    ) -> io::Result<Self> {
        check_active()?;
        #[cfg(unix)]
        let input = config
            .map(|mut file| {
                use std::os::unix::net::UnixStream;
                let (read, mut write) = UnixStream::pair()?;
                write.set_write_timeout(Some(std::time::Duration::from_millis(200)))?;
                io::copy(&mut file, &mut write)?;
                write.shutdown(std::net::Shutdown::Write)?;
                Ok::<_, io::Error>(read)
            })
            .transpose()?;
        #[cfg(unix)]
        let mut command = {
            let mut command = Command::new("/bin/sh");
            let signal = match stop {
                StopSignal::Quit => "QUIT",
                StopSignal::Term => "TERM",
            };
            command
                .args(["-c", SUPERVISOR, "flyenv-service", signal])
                .arg(if input.is_some() { "stdin" } else { "" })
                .arg(pid_receipt.unwrap_or_else(|| Path::new("")))
                .arg(executable);
            if input.is_some() {
                command.arg("-");
            }
            command
        };
        #[cfg(not(unix))]
        let mut command = {
            let _ = (stop, pid_receipt);
            if config.is_some() {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "Private input requires Unix",
                ));
            }
            Command::new(executable)
        };
        // Stdout is otherwise discarded. Use its descriptor to carry the one-shot
        // input into the service, then close it in the supervisor before forking
        // the watcher. Stdin remains the independent lifecycle control channel.
        #[cfg(unix)]
        let output = input
            .map(|stream| Stdio::from(std::os::fd::OwnedFd::from(stream)))
            .unwrap_or_else(Stdio::null);
        #[cfg(not(unix))]
        let output = Stdio::null();
        command
            .args(arguments)
            .current_dir(directory)
            .stdin(Stdio::piped())
            .stdout(output)
            .stderr(stderr)
            .spawn()
            .map(Self)
    }

    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.0.try_wait()
    }

    /// Close our private supervisor pipe. Other platforms supply the module's
    /// graceful shutdown command against its verified private instance.
    pub fn request_stop<E>(
        &mut self,
        platform_stop: impl FnOnce() -> Result<(), E>,
    ) -> Result<(), E> {
        #[cfg(unix)]
        {
            let _ = platform_stop;
            drop(self.0.stdin.take());
            Ok(())
        }
        #[cfg(not(unix))]
        platform_stop()
    }
}

/// Run a module-selected version probe with separate argv and retain both streams.
pub fn version_output(executable: &Path, arg: &str) -> io::Result<(bool, String)> {
    let output = command_output(
        Command::new(executable).arg(arg),
        std::time::Duration::from_secs(5),
    )?;
    Ok(version_text(output))
}

pub(crate) fn version_text(output: std::process::Output) -> (bool, String) {
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    (output.status.success(), text)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{
        thread,
        time::{Duration, Instant},
    };

    #[test]
    fn stops_the_owned_process_and_keeps_an_unrelated_child_alive() {
        let mut other = Command::new("/bin/sleep").arg("60").spawn().unwrap();
        let mut owned = OwnedProcess::start(
            Path::new("/bin/sleep"),
            &["60".into()],
            Path::new("/"),
            File::open("/dev/null").unwrap(),
            StopSignal::Term,
        )
        .unwrap();
        owned.request_stop::<io::Error>(|| unreachable!()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(4);
        while owned.try_wait().unwrap().is_none() {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(10));
        }
        let still_running = other.try_wait().unwrap().is_none();
        other.kill().unwrap();
        other.wait().unwrap();
        assert!(still_running);
    }
}

#[cfg(test)]
#[path = "command_tests.rs"]
mod command_tests;
