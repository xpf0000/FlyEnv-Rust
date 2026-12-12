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
    Ok(unsafe { info.assume_init().si_pid() } != 0)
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

pub(crate) fn command_output_checked(
    command: &mut Command,
    timeout: Duration,
    check: impl Fn() -> io::Result<()>,
) -> io::Result<Output> {
    supervised_output(command, timeout, false, OUTPUT_LIMIT, check)
}

/// Large local catalog responses retain the same deadline, cancellation and process ownership.
#[cfg(target_os = "macos")]
pub fn catalog_output(command: &mut Command, timeout: Duration) -> io::Result<Output> {
    supervised_output(command, timeout, false, 16 * 1024 * 1024, check_active)
}

/// Isolated tools receive only the environment explicitly set on the Command.
/// The Unix supervisor itself must clear its environment before forwarding it.
pub fn isolated_output(
    command: &mut Command,
    timeout: Duration,
    check: impl Fn() -> io::Result<()>,
) -> io::Result<Output> {
    supervised_output(command, timeout, true, OUTPUT_LIMIT, || {
        check_active()?;
        check()
    })
}

fn supervised_output(
    command: &mut Command,
    timeout: Duration,
    isolated: bool,
    limit: u64,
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
        shell
            .process_group(0)
            .args([
                "-c",
                r#"
exec 3<&0
( IFS= read -r message <&3; kill -KILL -$$ ) &
# Keep the EOF watcher alive until the parent reaps the entire group.
# Darwin may reject signalling a group containing only its zombie leader.
"$@" </dev/null 3<&-
exit $?
"#,
                "flyenv-probe",
            ])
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
        let _ = isolated;
        command.stdin(Stdio::null());
    }
    let mut child = command
        .stdout(stdout.try_clone()?)
        .stderr(stderr.try_clone()?)
        .spawn()?;
    let deadline = Instant::now() + timeout;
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
        if Instant::now() >= deadline {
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
