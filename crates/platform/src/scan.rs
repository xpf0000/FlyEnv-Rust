use std::{
    io,
    sync::{
        Condvar, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

const SCAN_TIMEOUT: Duration = Duration::from_secs(30);

/// Read successful version lines in stdout-then-stderr order. A warning
/// without a trailing newline must not corrupt the other stream's first line.
/// Failed commands keep their original streams for diagnostics.
#[cfg(target_os = "macos")]
pub fn merge_version_streams(mut output: std::process::Output) -> std::process::Output {
    if output.status.success() && !output.stderr.is_empty() {
        if !output.stdout.is_empty() && !output.stdout.ends_with(b"\n") {
            output.stdout.push(b'\n');
        }
        output.stdout.append(&mut output.stderr);
    }
    output
}

/// A version miss stays a non-executable installation issue. As in Version.ts,
/// only failed invocations have command output to show. A successful invocation
/// without a recognized banner uses the renderer's localized explanation.
pub fn version_probe_error(
    bin: &std::path::Path,
    arg: &str,
    output: &std::process::Output,
    fallback: &str,
) -> flyenv_shared::Error {
    use flyenv_shared::Error;
    if output.status.success() {
        return Error::new("version", fallback).with_cause_code("unrecognizedVersion");
    }
    // Only the fixed version arguments and bounded output of this probe are
    // relevant. Do not format the Command with its environment.
    let command = format!("\"{}\" {arg}", bin.display());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let mut message = command.clone();
    for text in [stdout.as_ref(), stderr.as_ref()] {
        if !text.trim().is_empty() {
            message.push('\n');
            message.push_str(text);
        }
    }
    // Version.ts appends the Node exec error, including stderr a second time.
    message.push_str("\nError: Command failed: ");
    message.push_str(&command);
    message.push('\n');
    message.push_str(&stderr);
    Error::new("version", message)
}

thread_local! {
    static REQUEST_DEADLINE: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}

// Superseding a module list invalidates its own scan while the independent
// application cancellation token continues to cover every admitted request.
thread_local! {
    static LIST_CANCEL: std::cell::RefCell<Option<crate::command::Cancellation>> = const { std::cell::RefCell::new(None) };
}

pub fn with_list_cancellation<T>(
    token: &crate::command::Cancellation,
    action: impl FnOnce() -> T,
) -> T {
    struct Restore(Option<crate::command::Cancellation>);
    impl Drop for Restore {
        fn drop(&mut self) {
            LIST_CANCEL.replace(self.0.take());
        }
    }
    let _restore = Restore(LIST_CANCEL.replace(Some(token.clone())));
    action()
}

fn check_scan_active() -> io::Result<()> {
    crate::command::check_active()?;
    if LIST_CANCEL.with_borrow(|c| {
        c.as_ref()
            .is_some_and(crate::command::Cancellation::cancelled)
    }) {
        Err(io::Error::new(
            io::ErrorKind::Interrupted,
            "installation scan superseded",
        ))
    } else {
        Ok(())
    }
}

/// One absolute budget follows a query through list waits, scan admission and child processes.
pub fn deadline() -> Instant {
    REQUEST_DEADLINE
        .get()
        .unwrap_or_else(|| Instant::now() + SCAN_TIMEOUT)
}

pub fn with_deadline<T>(limit: Instant, action: impl FnOnce() -> T) -> T {
    struct Restore(Option<Instant>);
    impl Drop for Restore {
        fn drop(&mut self) {
            REQUEST_DEADLINE.set(self.0);
        }
    }
    let previous = REQUEST_DEADLINE.get();
    let _restore = Restore(previous);
    REQUEST_DEADLINE.set(Some(previous.map_or(limit, |old| old.min(limit))));
    action()
}

pub fn check_deadline(limit: Instant) -> io::Result<()> {
    check_scan_active()?;
    if Instant::now() >= limit {
        Err(timeout())
    } else {
        Ok(())
    }
}

const MAX_SCANS: usize = 2;

struct Slots {
    active: Mutex<usize>,
    changed: Condvar,
}

static SLOTS: Slots = Slots {
    active: Mutex::new(0),
    changed: Condvar::new(),
};

#[derive(Default)]
pub struct ScanControl {
    revision: AtomicU64,
    owner: Mutex<()>,
}

pub struct ScanPermit<'a> {
    control: &'a ScanControl,
    revision: u64,
    slots: &'a Slots,
    deadline: Instant,
}

fn timeout() -> io::Error {
    io::Error::new(io::ErrorKind::TimedOut, "version scan deadline exceeded")
}

impl Slots {
    fn acquire<'a>(
        &'a self,
        control: &'a ScanControl,
        revision: u64,
        deadline: Instant,
    ) -> io::Result<ScanPermit<'a>> {
        let mut count = self
            .active
            .lock()
            .map_err(|_| io::Error::other("version scan lock poisoned"))?;
        loop {
            control.check(revision)?;
            let left = deadline
                .checked_duration_since(Instant::now())
                .ok_or_else(timeout)?;
            if *count < MAX_SCANS {
                *count += 1;
                return Ok(ScanPermit {
                    slots: self,
                    control,
                    revision,
                    deadline,
                });
            }
            (count, _) = self
                .changed
                .wait_timeout(count, left.min(Duration::from_millis(100)))
                .map_err(|_| io::Error::other("version scan lock poisoned"))?;
        }
    }
}

impl ScanControl {
    /// Runtime binding verification and an installed-list request can arrive
    /// together. Wait outside the global slots, preserving each caller's
    /// cancellation and deadline. Other scan users keep supersession semantics.
    pub fn with_owner<T>(
        &self,
        run: impl FnOnce() -> flyenv_shared::Result<T>,
    ) -> flyenv_shared::Result<T> {
        let limit = deadline();
        with_deadline(limit, || {
            loop {
                check_deadline(limit)?;
                match self.owner.try_lock() {
                    Ok(_guard) => return run(),
                    Err(std::sync::TryLockError::WouldBlock) => {
                        std::thread::sleep(Duration::from_millis(20))
                    }
                    Err(std::sync::TryLockError::Poisoned(_)) => {
                        return Err(flyenv_shared::Error::new(
                            "lock",
                            "Runtime scan unavailable",
                        ));
                    }
                }
            }
        })
    }

    pub fn start(&self) -> io::Result<ScanPermit<'_>> {
        let deadline = deadline();
        check_deadline(deadline)?;
        let revision = self.revision.fetch_add(1, Ordering::AcqRel).wrapping_add(1);
        SLOTS.changed.notify_all();
        SLOTS.acquire(self, revision, deadline)
    }

    fn check(&self, revision: u64) -> io::Result<()> {
        check_scan_active()?;
        if self.revision.load(Ordering::Acquire) == revision {
            Ok(())
        } else {
            Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "version scan superseded",
            ))
        }
    }
}

impl ScanPermit<'_> {
    pub fn command_output(
        &self,
        command: &mut std::process::Command,
        limit: Duration,
    ) -> io::Result<std::process::Output> {
        let remaining = self
            .deadline
            .checked_duration_since(Instant::now())
            .ok_or_else(timeout)?;
        crate::command::command_output_checked(command, remaining.min(limit), || self.check())
    }

    /// For probes which explicitly replace their environment. On Unix the
    /// supervisor must clear its own environment before starting the child.
    pub fn isolated_output(
        &self,
        command: &mut std::process::Command,
        limit: Duration,
    ) -> io::Result<std::process::Output> {
        let remaining = self
            .deadline
            .checked_duration_since(Instant::now())
            .ok_or_else(timeout)?;
        crate::command::isolated_output(command, remaining.min(limit), || self.check())
    }

    pub fn version_output(
        &self,
        executable: &std::path::Path,
        arg: &str,
    ) -> io::Result<(bool, String)> {
        let mut command = std::process::Command::new(executable);
        command.arg(arg);
        if let Some(directory) = executable.parent() {
            command.current_dir(directory);
        }
        let output = self.command_output(&mut command, Duration::from_secs(5))?;
        if !output.status.success() {
            executable.metadata()?;
            return Err(io::Error::other(format!(
                "Version command exited with {}",
                output.status
            )));
        }
        Ok(crate::process::version_text(output))
    }

    pub fn check(&self) -> io::Result<()> {
        self.control.check(self.revision)?;
        self.deadline
            .checked_duration_since(Instant::now())
            .map(|_| ())
            .ok_or_else(timeout)
    }
}

impl Drop for ScanPermit<'_> {
    fn drop(&mut self) {
        let mut count = self.slots.active.lock().unwrap_or_else(|e| e.into_inner());
        *count -= 1;
        self.slots.changed.notify_one();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn failed_version_diagnostic_matches_exec_with_both_streams_or_no_output() {
        use std::{os::unix::process::ExitStatusExt, path::Path, process::Output};

        let command = "\"/a path/bin\" version";
        for (out, err, combined) in [
            ("info\n", "bad\n", "info\n\nbad\n\n"),
            ("info", "", "info\n"),
            ("   ", "bad", "bad\n"),
            ("", "  \n", ""),
            ("", "", ""),
        ] {
            let output = Output {
                status: std::process::ExitStatus::from_raw(7 << 8),
                stdout: out.as_bytes().to_vec(),
                stderr: err.as_bytes().to_vec(),
            };
            let error = version_probe_error(Path::new("/a path/bin"), "version", &output, "");
            assert_eq!(
                error.message,
                format!("{command}\n{combined}Error: Command failed: {command}\n{err}")
            );
        }
    }

    #[test]
    fn permits_limit_work_and_reject_expired_or_superseded_scans() {
        let slots = Slots {
            active: Mutex::new(0),
            changed: Condvar::new(),
        };
        let controls: [ScanControl; 3] = Default::default();
        let deadline = Instant::now() + Duration::from_secs(30);
        let first = slots.acquire(&controls[0], 0, deadline).unwrap();
        let second = slots.acquire(&controls[1], 0, deadline).unwrap();
        assert_eq!(*slots.active.lock().unwrap(), MAX_SCANS);
        assert!(slots.acquire(&controls[2], 0, Instant::now()).is_err());
        controls[0].revision.fetch_add(1, Ordering::Release);
        assert_eq!(
            first.check().unwrap_err().kind(),
            io::ErrorKind::Interrupted
        );
        drop(first);
        let third = slots.acquire(&controls[2], 0, deadline).unwrap();
        drop((second, third));
        assert_eq!(*slots.active.lock().unwrap(), 0);
    }
}

#[cfg(all(test, unix))]
#[path = "scan_budget_tests.rs"]
mod budget_tests;
