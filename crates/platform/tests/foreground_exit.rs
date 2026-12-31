//! macOS can report a stopped child to waitid even with WEXITED only.
#![cfg(target_os = "macos")]

use flyenv_platform::{
    command::{Cancellation, command_output},
    process::OwnedProcess,
};
use std::{
    io,
    os::unix::process::ExitStatusExt,
    process::Command,
    thread,
    time::{Duration, Instant},
};

fn wait_for(mut ready: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(6);
    while !ready() {
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn stopped_foreground_member_keeps_its_identity_and_actual_exit_status() {
    let mut cmd = Command::new("/bin/sh");
    cmd.args(["-c", "kill -STOP $$; exit 23"]);
    let mut group = OwnedProcess::start_foreground_group(
        cmd,
        tempfile::tempfile().unwrap(),
        tempfile::tempfile().unwrap(),
    )
    .unwrap();
    let pid = group.group_id().unwrap();
    wait_for(|| {
        let state = Command::new("/bin/ps")
            .args(["-p", &pid.to_string(), "-o", "state="])
            .output()
            .unwrap();
        state.stdout.starts_with(b"T")
    });
    for _ in 0..3 {
        assert!(group.try_wait().unwrap().is_none());
        assert!(group.owns_group_member(pid));
    }
    // SAFETY: this is our live, unreaped private group leader.
    assert_eq!(unsafe { libc::kill(pid as i32, libc::SIGCONT) }, 0);
    wait_for(|| {
        group.try_wait().unwrap().is_some_and(|exit| {
            assert_eq!(exit.code(), Some(23));
            true
        })
    });
}

#[test]
fn signal_exit_is_reaped_with_the_original_signal() {
    let mut cmd = Command::new("/bin/sh");
    cmd.args(["-c", "kill -TERM $$"]);
    let mut group = OwnedProcess::start_foreground_group(
        cmd,
        tempfile::tempfile().unwrap(),
        tempfile::tempfile().unwrap(),
    )
    .unwrap();
    wait_for(|| {
        group.try_wait().unwrap().is_some_and(|exit| {
            assert_eq!(exit.signal(), Some(libc::SIGTERM));
            true
        })
    });
}

#[test]
fn suspended_probe_still_respects_timeout_and_cancellation() {
    let dir = tempfile::tempdir().unwrap();
    for cancel in [false, true] {
        let started = dir.path().join(if cancel { "cancel" } else { "timeout" });
        let token = Cancellation::default();
        let active = token.clone();
        let marker = started.clone();
        let job = thread::spawn(move || {
            let mut cmd = Command::new("/bin/sh");
            cmd.args(["-c", r#"echo $$ > "$1"; kill -STOP $$"#, "probe"])
                .arg(marker);
            let seconds = if cancel { 10 } else { 1 };
            active.run(|| command_output(&mut cmd, Duration::from_secs(seconds)))
        });
        wait_for(|| started.exists());
        let expected = if cancel {
            token.cancel();
            io::ErrorKind::Interrupted
        } else {
            io::ErrorKind::TimedOut
        };
        assert_eq!(job.join().unwrap().unwrap_err().kind(), expected);
        let pid: i32 = std::fs::read_to_string(started)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert!(pid > 1);
        // SAFETY: a zero signal only checks for the test child's existence.
        wait_for(|| unsafe { libc::kill(pid, 0) } == -1);
    }
}
