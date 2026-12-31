//! Cancellation follows the synchronous host request into its OS operations.
use std::{
    cell::RefCell,
    io::{self, Read, Seek},
    process::{Child, Command, Output, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Default, Clone)]
pub struct Cancellation(Arc<AtomicBool>);

thread_local! {
    static ACTIVE: RefCell<Option<Cancellation>> = const { RefCell::new(None) };
}

impl Cancellation {
    pub(crate) fn cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }
    pub fn current() -> Option<Self> {
        ACTIVE.with_borrow(Clone::clone)
    }
    pub fn run<T>(&self, action: impl FnOnce() -> T) -> T {
        struct Restore(Option<Cancellation>);
        impl Drop for Restore {
            fn drop(&mut self) {
                ACTIVE.replace(self.0.take());
            }
        }
        let _restore = Restore(ACTIVE.replace(Some(self.clone())));
        action()
    }
}

pub fn check_active() -> io::Result<()> {
    if ACTIVE.with_borrow(|token| token.as_ref().is_some_and(Cancellation::cancelled)) {
        Err(io::Error::new(
            io::ErrorKind::Interrupted,
            "Application is closing",
        ))
    } else {
        Ok(())
    }
}

const OUTPUT_LIMIT: u64 = 1024 * 1024;

// waitid observes exit without reaping. The child PID therefore stays reserved until
// we have signalled its private group, even if the executable left a child behind.
#[cfg(unix)]
pub(crate) fn finished(child: &mut Child) -> io::Result<bool> {
    use std::mem::MaybeUninit;
    let mut info = MaybeUninit::<libc::siginfo_t>::zeroed();
    // SAFETY: the buffer is sized for siginfo_t; child is our unreaped child.
    let rc = unsafe {
        libc::waitid(
            libc::P_PID,
            child.id() as _,
            info.as_mut_ptr(),
            libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
        )
    };
    if rc < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: waitid succeeded and zero initialization covers a no-change return.
    let info = unsafe { info.assume_init() };
    // SAFETY: waitid fills the child event fields for this P_PID request.
    let pid = unsafe { info.si_pid() };
    // Darwin can return CLD_STOPPED even with WEXITED alone. Keep the
    // live process group and its stop deadline intact until actual exit.
    #[cfg(target_os = "macos")]
    {
        Ok(pid == child.id() as libc::pid_t
            && matches!(
                info.si_code,
                libc::CLD_EXITED | libc::CLD_KILLED | libc::CLD_DUMPED
            ))
    }
    #[cfg(not(target_os = "macos"))]
    {
        Ok(pid != 0)
    }
}
#[cfg(not(unix))]
pub(crate) fn finished(child: &mut Child) -> io::Result<bool> {
    Ok(child.try_wait()?.is_some())
}

#[cfg(unix)]
pub(crate) fn terminate(child: &mut Child) -> io::Result<()> {
    // SAFETY: process_group(0) made this unreaped child's PID the private pgid.
    let rc = unsafe { libc::kill(-(child.id() as libc::pid_t), libc::SIGKILL) };
    if rc == 0 {
        return Ok(());
    }
    let error = io::Error::last_os_error();
    if error.raw_os_error() == Some(libc::ESRCH) {
        Ok(())
    } else {
        Err(error)
    }
}

#[cfg(not(unix))]
pub(crate) fn terminate(child: &mut Child) -> io::Result<()> {
    if child.try_wait()?.is_none() {
        child.kill()?;
    }
    Ok(())
}

pub fn command_output(command: &mut Command, timeout: Duration) -> io::Result<Output> {
    command_output_checked(command, timeout, check_active)
}

/// A bounded OS inventory with the same cancellation and deadline as other commands.
pub fn command_output_with_limit(
    command: &mut Command,
    timeout: Duration,
    limit: u64,
) -> io::Result<Output> {
    supervised_output(command, Some(timeout), false, limit, None, check_active)
}

pub(crate) fn command_output_checked(
    command: &mut Command,
    timeout: Duration,
    check: impl Fn() -> io::Result<()>,
) -> io::Result<Output> {
    supervised_output(command, Some(timeout), false, OUTPUT_LIMIT, None, check)
}

/// Large local catalog responses retain the same deadline, cancellation and process ownership.
#[cfg(any(target_os = "macos", windows))]
pub fn catalog_output(command: &mut Command, timeout: Duration) -> io::Result<Output> {
    supervised_output(
        command,
        Some(timeout),
        false,
        16 * 1024 * 1024,
        None,
        check_active,
    )
}

/// Isolated tools receive only the environment explicitly set on the Command.
/// The Unix supervisor itself must clear its environment before forwarding it.
pub fn isolated_output(
    command: &mut Command,
    timeout: Duration,
    check: impl Fn() -> io::Result<()>,
) -> io::Result<Output> {
    supervised_output(command, Some(timeout), true, OUTPUT_LIMIT, None, || {
        check_active()?;
        check()
    })
}

/// The Helper renderer stops waiting after five minutes. The Unix system
/// prompt remains owned until the user answers or the application shuts
/// down. Keep the isolated environment, output cap and EOF supervisor.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) fn helper_authorization(command: &mut Command) -> io::Result<Output> {
    supervised_output(command, None, true, OUTPUT_LIMIT, None, check_active)
}

/// Preserve the supervisor's separate EOF control pipe while giving the tool
/// a private seekable snapshot. No path or file contents enter the shell code.
#[cfg(target_os = "macos")]
pub(crate) fn isolated_file_input(
    command: &mut Command,
    input: &std::fs::File,
    timeout: Duration,
) -> io::Result<Output> {
    supervised_output(
        command,
        Some(timeout),
        true,
        OUTPUT_LIMIT,
        Some(input),
        check_active,
    )
}

fn supervised_output(
    command: &mut Command,
    timeout: Option<Duration>,
    isolated: bool,
    limit: u64,
    input: Option<&std::fs::File>,
    check: impl Fn() -> io::Result<()>,
) -> io::Result<Output> {
    check()?;
    let mut stdout = tempfile::tempfile()?;
    let mut stderr = tempfile::tempfile()?;
    // The supervisor owns the private process group. EOF on its control pipe also
    // arrives on abrupt host death, when no Rust destructor can run.
    #[cfg(unix)]
    let mut supervisor = {
        use std::os::unix::process::CommandExt;
        let mut shell = Command::new("/bin/sh");
        if isolated {
            shell.env_clear();
        }
        let redirect = if let Some(input) = input {
            use std::os::fd::AsRawFd;
            let fd = input.as_raw_fd();
            // SAFETY: the input file lives until spawn completes. Only the
            // forked child receives descriptor 4, via async-signal-safe calls.
            unsafe {
                shell.pre_exec(move || {
                    if libc::dup2(fd, 4) < 0 || libc::fcntl(4, libc::F_SETFD, 0) < 0 {
                        return Err(io::Error::last_os_error());
                    }
                    Ok(())
                });
            }
            "<&4 4<&-"
        } else {
            "</dev/null"
        };
        let script = format!(
            r#"
exec 3<&0
( IFS= read -r message <&3; kill -KILL -$$ ) &
# Keep the EOF watcher alive until the parent reaps the entire group.
# Darwin may reject signalling a group containing only its zombie leader.
"$@" {redirect} 3<&-
exit $?
"#
        );
        shell
            .process_group(0)
            .args(["-c", &script, "flyenv-probe"])
            .arg(command.get_program())
            .args(command.get_args());
        if let Some(dir) = command.get_current_dir() {
            shell.current_dir(dir);
        }
        for (key, value) in command.get_envs() {
            if let Some(value) = value {
                shell.env(key, value);
            } else {
                shell.env_remove(key);
            }
        }
        shell.stdin(Stdio::piped());
        shell
    };
    #[cfg(unix)]
    let command = &mut supervisor;
    #[cfg(not(unix))]
    {
        let _ = (isolated, input);
        command.stdin(Stdio::null());
    }
    let mut child = command
        .stdout(stdout.try_clone()?)
        .stderr(stderr.try_clone()?)
        .spawn()?;
    let deadline = timeout.map(|duration| Instant::now() + duration);
    let outcome = (|| loop {
        check()?;
        if stdout.metadata()?.len().max(stderr.metadata()?.len()) > limit {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Command output limit exceeded",
            ));
        }
        if finished(&mut child)? {
            return Ok(());
        }
        if deadline.is_some_and(|end| Instant::now() >= end) {
            return Err(io::Error::new(io::ErrorKind::TimedOut, "Command timed out"));
        }
        thread::sleep(Duration::from_millis(15));
    })();
    let terminated = terminate(&mut child);
    if let Err(error) = terminated {
        thread::spawn(move || child.wait());
        return Err(io::Error::other(format!(
            "Command cleanup unknown: {error}"
        )));
    }
    let reap_by = Instant::now() + Duration::from_secs(2);
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= reap_by {
            thread::spawn(move || child.wait());
            return Err(io::Error::other(
                "Command termination pending; child retained by reaper",
            ));
        }
        thread::sleep(Duration::from_millis(10));
    };
    outcome?;
    let collect = |file: &mut std::fs::File| -> io::Result<Vec<u8>> {
        file.rewind()?;
        let mut bytes = Vec::new();
        file.take(limit + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > limit {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Command output limit exceeded",
            ));
        }
        Ok(bytes)
    };
    Ok(Output {
        status,
        stdout: collect(&mut stdout)?,
        stderr: collect(&mut stderr)?,
    })
}

#[cfg(all(test, unix))]
mod isolated_tests {
    use super::*;
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[test]
    fn a_pending_helper_prompt_is_still_cancelled_at_shutdown() -> io::Result<()> {
        let ready = tempfile::tempdir()?;
        let started = ready.path().join("ready");
        let owner = Cancellation::default();
        let token = owner.clone();
        let mut command = Command::new("/bin/sh");
        command
            .args(["-c", r#"echo ready > "$1"; exec /bin/sleep 15"#, "prompt"])
            .arg(&started);
        let job = thread::spawn(move || token.run(|| helper_authorization(&mut command)));
        let end = Instant::now() + Duration::from_secs(4);
        while !started.exists() && !job.is_finished() && Instant::now() < end {
            thread::sleep(Duration::from_millis(10));
        }
        owner.cancel();
        let result = job
            .join()
            .map_err(|_| io::Error::other("prompt worker failed"))?;
        assert_eq!(std::fs::read_to_string(started)?.trim(), "ready");
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::Interrupted);
        Ok(())
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn private_file_reaches_stdin_without_losing_timeout_or_cancellation() {
        use std::io::Write;
        let mut file = tempfile::tempfile().unwrap();
        let bytes = b"\x30\x82\x04\0\x01$foo'\n";
        file.write_all(bytes).unwrap();
        file.rewind().unwrap();
        let read = || {
            let mut cmd = Command::new("/bin/cat");
            cmd.arg("/dev/stdin");
            cmd
        };
        let limit = Duration::from_secs(3);
        let out = isolated_file_input(&mut read(), &file, limit).unwrap();
        assert!(out.status.success());
        assert_eq!(out.stdout, bytes);
        assert!(
            isolated_output(&mut read(), limit, check_active)
                .unwrap()
                .stdout
                .is_empty()
        );
        let timeout = isolated_file_input(
            Command::new("/bin/sleep").arg("3"),
            &file,
            Duration::from_millis(50),
        )
        .unwrap_err();
        assert_eq!(timeout.kind(), io::ErrorKind::TimedOut);
        let token = Cancellation::default();
        token.cancel();
        let err = token
            .run(|| isolated_file_input(&mut read(), &file, limit))
            .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::Interrupted);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn catalog_output_limit_is_scoped_to_catalogs() {
        let read = |bytes: u64| {
            let mut cmd = Command::new("/usr/bin/head");
            cmd.args(["-c", &bytes.to_string(), "/dev/zero"]);
            cmd
        };
        let timeout = Duration::from_secs(5);
        let bytes = OUTPUT_LIMIT + 1;
        assert_eq!(
            command_output(&mut read(bytes), timeout)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(
            catalog_output(&mut read(bytes), timeout)
                .unwrap()
                .stdout
                .len() as u64,
            bytes
        );
        assert_eq!(
            catalog_output(&mut read(16 * OUTPUT_LIMIT + 1), timeout)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn private_command_receives_only_explicit_environment() {
        let mut cmd = Command::new("/bin/sh");
        cmd.env_clear().env("FLYENV_PACKAGE_TEST", "private").args([
            "-c",
            r#"test "$FLYENV_PACKAGE_TEST" = private && test -z "$HOME" && test -z "$USER""#,
        ]);
        let result = isolated_output(&mut cmd, Duration::from_secs(2), || Ok(())).unwrap();
        assert!(result.status.success());
        let interrupted = isolated_output(&mut cmd, Duration::from_secs(2), || {
            Err(io::ErrorKind::Interrupted.into())
        })
        .unwrap_err();
        assert_eq!(interrupted.kind(), io::ErrorKind::Interrupted);
    }
}
