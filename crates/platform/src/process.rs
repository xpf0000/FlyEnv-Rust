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

/// Only a missing PID counts as a harmless race after a failed taskkill.
/// Access denied and other query failures preserve the original failure.
#[cfg(windows)]
pub fn pid_missing(pid: u32) -> bool {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, ERROR_INVALID_PARAMETER, GetLastError},
        System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION},
    };
    // SAFETY: No pointers are passed. Close this query handle exactly once.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return GetLastError() == ERROR_INVALID_PARAMETER;
        }
        CloseHandle(handle);
    }
    false
}

#[derive(Clone, Copy)]
pub enum StopSignal {
    Interrupt,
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

enum ChildHandle {
    Local(Child),
    #[cfg(target_os = "linux")]
    Helper(crate::helper::low_port::Supervisor),
}
#[cfg(unix)]
impl ChildHandle {
    fn id(&self) -> u32 {
        match self {
            Self::Local(child) => child.id(),
            #[cfg(target_os = "linux")]
            Self::Helper(service) => service.group,
        }
    }
}

/// Set the isolated home and scratch locations after any per-release
/// variables have been applied. Do not inherit a desktop user's secrets.
pub fn service_environment<'a>(
    command: &'a mut Command,
    home: &Path,
    temp: &Path,
) -> &'a mut Command {
    command.env("HOME", home).env("TMPDIR", temp);
    #[cfg(unix)]
    command.env("PATH", "/usr/bin:/bin");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;
        command
            .creation_flags(CREATE_NO_WINDOW)
            .env("USERPROFILE", home)
            .env("TMP", temp)
            .env("TEMP", temp);
        if let Some(root) = std::env::var_os("SystemRoot") {
            command
                .env("SystemRoot", &root)
                .env("windir", &root)
                .env("PATH", Path::new(&root).join("System32"));
        }
    }
    command
}

/// Keep command arguments in the module. The version probe itself must
/// remain isolated from either a running server or the user's CLI settings.
pub fn service_probe(bin: &Path, home: &Path) -> Command {
    let mut command = Command::new(bin);
    command.env_clear();
    #[cfg(unix)]
    command.current_dir(home);
    #[cfg(windows)]
    command.current_dir(bin.parent().unwrap_or(home));
    service_environment(&mut command, home, home);
    command
}

/// Read the tail of the current failed launch, excluding earlier diagnostics.
pub fn read_log_at(file: &File, bytes: &mut [u8], offset: u64) -> io::Result<usize> {
    #[cfg(unix)]
    {
        std::os::unix::fs::FileExt::read_at(file, bytes, offset)
    }
    #[cfg(windows)]
    {
        std::os::windows::fs::FileExt::seek_read(file, bytes, offset)
    }
}

#[cfg(windows)]
mod windows_service;
#[cfg(windows)]
pub use windows_service::{owns_tcp_connection, windows_listeners};

pub struct OwnedProcess {
    #[cfg(windows)]
    job: Option<std::os::windows::io::OwnedHandle>,
    child: ChildHandle,
    private_group: bool,
    #[cfg(unix)]
    external: Option<ExternalService>,
}

#[cfg(unix)]
#[derive(Default)]
struct ExternalService {
    member: Option<u32>,
    stopping: Option<std::time::Instant>,
}

/// Read the executable and argv of a local process. macOS stores environment
/// entries after argv in this record, so only the declared argument count is returned.
#[cfg(target_os = "macos")]
pub fn process_arguments(pid: u32) -> io::Result<(OsString, Vec<OsString>)> {
    use std::os::unix::ffi::OsStringExt;

    let invalid = || {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid macOS process argument record",
        )
    };
    let pid = i32::try_from(pid).map_err(|_| invalid())?;
    let mut query = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid];
    let mut data = vec![0u8; 1024 * 1024];
    let mut length = data.len();
    // SAFETY: sysctl reads the complete three-element query and writes at most
    // length bytes to the allocated buffer. No replacement value is supplied.
    let result = unsafe {
        libc::sysctl(
            query.as_mut_ptr(),
            query.len() as _,
            data.as_mut_ptr().cast(),
            &mut length,
            std::ptr::null_mut(),
            0,
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    let data = data.get(..length).ok_or_else(invalid)?;
    let (count, data) = data
        .split_at_checked(std::mem::size_of::<i32>())
        .ok_or_else(invalid)?;
    let count = i32::from_ne_bytes(count.try_into().map_err(|_| invalid())?);
    let count = usize::try_from(count)
        .ok()
        .filter(|&count| count > 0 && count <= data.len())
        .ok_or_else(invalid)?;
    let end = data
        .iter()
        .position(|&byte| byte == 0)
        .ok_or_else(invalid)?;
    let executable = OsString::from_vec(data[..end].to_vec());
    let start = data[end..]
        .iter()
        .position(|&byte| byte != 0)
        .ok_or_else(invalid)?
        + end;
    let args: Vec<_> = data[start..]
        .split(|&byte| byte == 0)
        .take(count)
        .map(|argument| OsString::from_vec(argument.to_vec()))
        .collect();
    if args.len() != count {
        return Err(invalid());
    }
    Ok((executable, args))
}

impl OwnedProcess {
    #[cfg(target_os = "linux")]
    pub(crate) fn supervised(service: crate::helper::low_port::Supervisor) -> Self {
        Self {
            child: ChildHandle::Helper(service),
            private_group: true,
            external: None,
        }
    }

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
                StopSignal::Interrupt => "INT",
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
            .map(|child| Self {
                child: ChildHandle::Local(child),
                #[cfg(windows)]
                job: None,
                private_group: false,
                #[cfg(unix)]
                external: None,
            })
    }

    /// Supervise a foreground command and its descendants in their own process group.
    /// The group leader remains our unreaped child until residual members are retired.
    #[cfg(unix)]
    pub fn start_group(
        command: Command,
        stdout: File,
        stderr: File,
        receipt: &Path,
    ) -> io::Result<Self> {
        Self::start_project_group(command, stdout, stderr, Some(receipt))
    }

    /// The foreground executable replaces the group leader, so waitid observes
    /// its actual exit code or signal. A member of the same private group watches
    /// the control pipe and retires the group on host death.
    #[cfg(unix)]
    pub fn start_foreground_group(
        command: Command,
        stdout: File,
        stderr: File,
    ) -> io::Result<Self> {
        use std::os::unix::process::CommandExt;
        check_active()?;
        // POSIX shells ignore SIGINT in asynchronous jobs. The service must
        // be the foreground exec, including for programs with a default INT handler.
        #[cfg(target_os = "macos")]
        let (shell, options) = ("/bin/zsh", "-dfc");
        #[cfg(not(target_os = "macos"))]
        let (shell, options) = ("/bin/sh", "-c");
        let mut supervisor = Command::new(shell);
        // A runner started as a background job may itself ignore SIGINT.
        // Linux /bin/sh cannot undo a disposition ignored on entry with
        // `trap - INT`. Restore it before exec so the foreground service
        // receives its normal interrupt, including Go's default handler.
        #[cfg(target_os = "linux")]
        // SAFETY: signal is async-signal-safe and only affects the forked child.
        unsafe {
            supervisor.pre_exec(|| {
                if libc::signal(libc::SIGINT, libc::SIG_DFL) == libc::SIG_ERR {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
        supervisor
            .process_group(0)
            .args([
                options,
                r#"
exec 3<&0
(
    trap '' TERM
    IFS= read -r message <&3
    kill -TERM -$$
    /bin/sleep 2
    kill -KILL -$$
) >/dev/null 2>&1 &
trap - INT TERM
exec "$@" </dev/null 3<&-
"#,
                "flyenv-foreground",
            ])
            .arg(command.get_program())
            .args(command.get_args());
        if let Some(dir) = command.get_current_dir() {
            supervisor.current_dir(dir);
        }
        supervisor.env_clear();
        for (key, value) in command.get_envs() {
            if let Some(value) = value {
                supervisor.env(key, value);
            }
        }
        let child = supervisor
            .stdin(Stdio::piped())
            .stdout(stdout)
            .stderr(stderr)
            .spawn()?;
        Ok(Self {
            child: ChildHandle::Local(child),
            private_group: true,
            external: None,
        })
    }

    /// A launcher can exit before its service publishes a PID. Keep the group
    /// leader alive until the control pipe closes or the registered member exits.
    #[cfg(unix)]
    pub fn start_project_group(
        command: Command,
        stdout: File,
        stderr: File,
        receipt: Option<&Path>,
    ) -> io::Result<Self> {
        use std::os::unix::process::CommandExt;
        check_active()?;
        let mut supervisor = Command::new("/bin/sh");
        supervisor
            .process_group(0)
            .args([
                "-c",
                r#"
receipt=$1
shift
exec 3<&0
"$@" </dev/null 3<&- &
service=$!
trap '' TERM
( IFS= read -r message <&3
  kill -TERM -$$
  /bin/sleep 2
  # Leave the parent time to retire the live group. EOF also covers host death.
  if [ -z "$receipt" ]; then /bin/sleep 1; fi
  kill -KILL -$$
) &
if [ -z "$receipt" ]; then
  wait "$!"
  exit $?
fi
printf '%s\n' "$service" > "$receipt" || { kill -KILL -$$; exit 1; }
wait "$service"
exit $?
"#,
                "flyenv-project",
            ])
            .arg(receipt.unwrap_or_else(|| Path::new("")))
            .arg(command.get_program())
            .args(command.get_args());
        if let Some(dir) = command.get_current_dir() {
            supervisor.current_dir(dir);
        }
        // A caller supplies a complete environment, including its chosen PATH.
        supervisor.env_clear();
        for (name, value) in command.get_envs() {
            if let Some(value) = value {
                supervisor.env(name, value);
            }
        }
        supervisor
            .stdin(Stdio::piped())
            .stdout(stdout)
            .stderr(stderr)
            .spawn()
            .map(|child| Self {
                child: ChildHandle::Local(child),
                private_group: true,
                external: receipt.is_none().then(ExternalService::default),
            })
    }

    #[cfg(target_os = "linux")]
    pub fn supervised_command_matches(&self, pid: u32) -> Option<bool> {
        match &self.child {
            ChildHandle::Helper(service) => service.probe(pid, 0),
            ChildHandle::Local(_) => None,
        }
    }

    #[cfg(target_os = "linux")]
    pub fn supervised_loopback_listener(&self, pid: u32, port: u16) -> Option<bool> {
        match &self.child {
            ChildHandle::Helper(service) if port != 0 => service.probe(pid, port),
            ChildHandle::Helper(_) => Some(false),
            ChildHandle::Local(_) => None,
        }
    }

    #[cfg(unix)]
    pub fn owns_group_member(&self, pid: u32) -> bool {
        #[cfg(target_os = "linux")]
        if let ChildHandle::Helper(service) = &self.child {
            return service.owns(pid);
        }
        self.private_group
            && pid > 0
            && i32::try_from(pid)
                // SAFETY: getpgid only queries a checked positive PID.
                .is_ok_and(|id| unsafe { libc::getpgid(id) } == self.child.id() as libc::pid_t)
    }

    #[cfg(unix)]
    pub fn group_id(&self) -> Option<u32> {
        self.private_group.then(|| self.child.id())
    }

    #[cfg(unix)]
    pub fn terminate_member(&self, pid: u32) -> io::Result<()> {
        self.signal_member(pid, libc::SIGTERM)
    }

    #[cfg(unix)]
    pub fn interrupt_member(&self, pid: u32) -> io::Result<()> {
        self.signal_member(pid, libc::SIGINT)
    }

    #[cfg(unix)]
    fn signal_member(&self, pid: u32, signal: libc::c_int) -> io::Result<()> {
        if !self.owns_group_member(pid) {
            return Err(io::Error::other(
                "Service process is no longer in the owned group",
            ));
        }
        #[cfg(target_os = "linux")]
        if let ChildHandle::Helper(service) = &self.child {
            return service.signal(signal);
        }
        // SAFETY: pid is positive, representable and in our unreaped supervisor's private group.
        if unsafe { libc::kill(pid as libc::pid_t, signal) } < 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(libc::ESRCH) {
                return Err(error);
            }
        }
        Ok(())
    }

    #[cfg(unix)]
    pub fn track_group_member(&mut self, pid: u32) -> io::Result<()> {
        if self.group_id() == Some(pid) || !self.owns_group_member(pid) {
            return Err(io::Error::other(
                "Service process is no longer in the owned group",
            ));
        }
        self.external
            .as_mut()
            .ok_or_else(|| io::Error::other("Missing PID file supervisor"))?
            .member = Some(pid);
        Ok(())
    }

    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        #[cfg(unix)]
        if matches!(&self.child,ChildHandle::Local(child) if child.stdin.is_some())
            && self
                .external
                .as_ref()
                .and_then(|service| service.member)
                .is_some_and(|pid| !self.owns_group_member(pid))
        {
            self.request_stop::<io::Error>(|| Ok(()))?;
        }
        match &mut self.child {
            #[cfg(target_os = "linux")]
            ChildHandle::Helper(service) => service.try_wait(),
            ChildHandle::Local(child) => {
                #[cfg(unix)]
                if self.private_group
                    && self
                        .external
                        .as_ref()
                        .and_then(|service| service.stopping)
                        .is_some_and(|start| start.elapsed() >= std::time::Duration::from_secs(2))
                {
                    // macOS can report EPERM for an already dead group containing only
                    // zombies. Signal while the supervisor still pins the live group.
                    crate::command::terminate(child)?;
                    self.private_group = false;
                }
                if self.private_group {
                    if !crate::command::finished(child)? {
                        return Ok(None);
                    }
                    crate::command::terminate(child)?;
                    self.private_group = false;
                }
                child.try_wait()
            }
        }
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
            if let Some(service) = &mut self.external {
                service.stopping.get_or_insert_with(std::time::Instant::now);
            }
            match &mut self.child {
                ChildHandle::Local(child) => drop(child.stdin.take()),
                #[cfg(target_os = "linux")]
                ChildHandle::Helper(service) => service.stop(),
            }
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

#[cfg(all(test, unix))]
mod group_tests {
    use super::*;
    use std::{
        fs, thread,
        time::{Duration, Instant},
    };

    fn wait_for(mut predicate: impl FnMut() -> bool) {
        let until = Instant::now() + Duration::from_secs(6);
        while !predicate() {
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(20));
        }
    }
    #[test]
    fn group_receipt_matches_direct_child_and_stop_retires_an_ignoring_grandchild() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let mut cmd = Command::new("/bin/sh");
        cmd.current_dir(root).env("PROJECT_TEST","bound").args(["-c",
            "echo \"$PROJECT_TEST\"; echo error >&2; (trap '' TERM; exec /bin/sleep 30) & echo $! > descendant; wait"]);
        let receipt = root.join("started");
        let mut service = OwnedProcess::start_group(
            cmd,
            File::create(root.join("out")).unwrap(),
            File::create(root.join("err")).unwrap(),
            &receipt,
        )
        .unwrap();
        let read_pid = |file: &Path| fs::read_to_string(file).ok()?.trim().parse::<u32>().ok();
        wait_for(|| read_pid(&receipt).is_some() && read_pid(&root.join("descendant")).is_some());
        let child = read_pid(&receipt).unwrap();
        let grandchild = read_pid(&root.join("descendant")).unwrap();
        assert!(service.owns_group_member(child) && service.owns_group_member(grandchild));
        assert!(!service.owns_group_member(std::process::id()));
        assert_eq!(fs::read(root.join("out")).unwrap(), b"bound\n");
        assert_eq!(fs::read(root.join("err")).unwrap(), b"error\n");
        service.request_stop(|| Ok::<_, io::Error>(())).unwrap();
        wait_for(|| service.try_wait().unwrap().is_some());
        wait_for(|| {
            // SAFETY: signal zero checks only for the existence of the test child.
            (unsafe { libc::kill(grandchild as i32, 0) }) < 0
        });
        assert!(service.try_wait().unwrap().is_some());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn foreground_group_retires_on_host_death_even_if_term_is_ignored() {
        const CHILD: &str = "FLYENV_TEST_FOREGROUND_HELPER";
        if let Some(dir) = std::env::var_os(CHILD) {
            let root = Path::new(&dir);
            let mut cmd = Command::new("/bin/sh");
            cmd.current_dir(root)
                .args(["-c", "trap '' TERM; /bin/sleep 30 & echo $$ $! > ids; wait"]);
            let mut service = OwnedProcess::start_foreground_group(
                cmd,
                File::create(root.join("out")).unwrap(),
                File::create(root.join("err")).unwrap(),
            )
            .unwrap();
            wait_for(|| service.try_wait().unwrap().is_some());
            return;
        }
        let tmp = tempfile::tempdir().unwrap();
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact","process::group_tests::foreground_group_retires_on_host_death_even_if_term_is_ignored"])
            .env(CHILD, tmp.path())
            .stdout(Stdio::null()).spawn().unwrap();
        let ids = tmp.path().join("ids");
        wait_for(|| {
            fs::read_to_string(&ids).is_ok_and(|text| text.split_whitespace().count() == 2)
        });
        let group = fs::read_to_string(&ids)
            .unwrap()
            .split_whitespace()
            .map(|s| s.parse::<i32>().unwrap())
            .collect::<Vec<_>>();
        child.kill().unwrap();
        child.wait().unwrap();
        for pid in group {
            assert!(pid > 1);
            wait_for(|| {
                // SAFETY: signal zero checks only for the existence of our test processes.
                (unsafe { libc::kill(pid, 0) }) < 0
            });
        }
    }
}
