//! Isolated equivalents of FlyEnv a9c8714d scripts/homebrew-package-runner-test.ts.
//! No system package manager is invoked. All test children self-terminate.
#![cfg(target_os = "macos")]
use flyenv_terminal::{CommandSpec, Program, SessionOptions, TerminalBatch, TerminalManager};
use nix::{errno::Errno, sys::signal::kill, unistd::Pid};
use std::{
    thread,
    time::{Duration, Instant},
};

const PROGRAM: &str = r#"
import os, signal, subprocess, sys, time
mode = sys.argv[1]
if mode == 'child':
    for s in (signal.SIGHUP, signal.SIGTERM, signal.SIGINT):
        signal.signal(s, signal.SIG_IGN)
    print(os.getpid(), flush=True)
    time.sleep(6)
    sys.exit(0)

def stop(*_):
    time.sleep(.15)
    sys.exit(0)

signal.signal(signal.SIGTERM, stop)
worker = subprocess.Popen([sys.executable, '-c', sys.argv[2], 'child'],
                          start_new_session=mode != 'group',
                          stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                          stderr=subprocess.DEVNULL)
print(worker.stdout.readline().decode().strip(), flush=True)
if mode == 'early':
    # Hand off after admission has observed the child.
    input()
    sys.exit(7)
time.sleep(6)
"#;

fn eventually<T>(mut f: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(4);
    loop {
        if let Some(value) = f() {
            return value;
        }
        assert!(Instant::now() < deadline, "package terminal timed out");
        thread::sleep(Duration::from_millis(20));
    }
}

fn start(manager: &TerminalManager, mode: &str) -> (u64, Pid) {
    let options = SessionOptions::new(mode);
    let spec = CommandSpec {
        program: Program::Executable {
            path: "/usr/bin/python3".into(),
            args: vec!["-c".into(), PROGRAM.into(), mode.into(), PROGRAM.into()],
        },
        ..Default::default()
    };
    let opened = manager
        .open_managed(options, "isolated-formula", spec, || Ok(()))
        .unwrap();
    let pid = eventually(|| {
        manager
            .read(opened.id, 0)
            .unwrap()
            .data
            .trim()
            .parse::<i32>()
            .ok()
    });
    let pid = Pid::from_raw(pid);
    assert_eq!(kill(pid, None), Ok(()));
    assert_eq!(manager.running(opened.id).unwrap(), Some(true));
    (opened.id, pid)
}

fn finish(manager: &TerminalManager, id: u64) -> TerminalBatch {
    eventually(|| {
        let batch = manager.read(id, 0).unwrap();
        batch.finished.then_some(batch)
    })
}

#[test]
fn close_waits_for_group_and_detached_children() {
    for mode in ["group", "detached"] {
        let manager = TerminalManager::default();
        let (id, pid) = start(&manager, mode);
        let result = manager.close(id).unwrap();
        assert_eq!(kill(pid, None), Err(Errno::ESRCH), "{mode} child survived");
        assert!(result.canceled);
        assert_eq!(result.code, Some(0));
        assert_eq!(manager.running(id).unwrap(), None);
    }
}

#[test]
fn ctrl_c_settles_after_real_exit_even_if_term_handler_returns_zero() {
    let manager = TerminalManager::default();
    let (id, pid) = start(&manager, "detached");
    manager.write(id, "\x03").unwrap();
    manager.write(id, "\x03").unwrap();
    let result = finish(&manager, id);
    assert!(result.canceled);
    assert_eq!(kill(pid, None), Err(Errno::ESRCH));
    assert_eq!(result.code, Some(0));
    assert_eq!(manager.running(id).unwrap(), Some(false));
    manager.close(id).unwrap();
}

#[test]
fn leader_exit_does_not_release_mutation_while_detached_child_runs() {
    let manager = TerminalManager::default();
    let (id, pid) = start(&manager, "early");
    manager.write(id, "go\r").unwrap();
    thread::sleep(Duration::from_millis(400));
    assert_eq!(manager.running(id).unwrap(), Some(true));
    assert_eq!(manager.read(id, 0).unwrap().code, None);
    let result = manager.close(id).unwrap();
    assert_eq!(kill(pid, None), Err(Errno::ESRCH));
    assert!(result.canceled);
    assert_eq!(result.code, Some(7));
}

#[test]
fn fast_natural_exit_is_not_canceled_on_later_close() {
    let manager = TerminalManager::default();
    for (program, code) in [("/usr/bin/true", 0), ("/usr/bin/false", 1)] {
        let command = CommandSpec {
            program: Program::Executable {
                path: program.into(),
                args: vec![],
            },
            ..Default::default()
        };
        let id = manager
            .open_managed(
                SessionOptions::new("fast"),
                "isolated-formula",
                command,
                || Ok(()),
            )
            .unwrap()
            .id;
        let status = finish(&manager, id);
        assert_eq!(status.code, Some(code));
        assert!(!status.canceled);
        assert!(!manager.close(id).unwrap().canceled);
    }
}

#[test]
fn shutdown_reaps_detached_child() {
    let manager = TerminalManager::default();
    let (id, pid) = start(&manager, "detached");
    manager.close_all().unwrap();
    assert_eq!(kill(pid, None), Err(Errno::ESRCH));
    assert_eq!(manager.running(id).unwrap(), None);
}

#[test]
fn prewarmed_pty_reserves_its_identity_until_launch_drop_or_shutdown() {
    let manager = TerminalManager::default();
    let mut options = SessionOptions::new("update");
    options.namespace = Some("fixture".into());
    let reserve = || {
        manager
            .reserve_managed(options.clone(), "package", CommandSpec::default())
            .unwrap()
    };
    let shell = |options| manager.open(options, "shell", CommandSpec::default());
    let pty = reserve();
    assert!(shell(options.clone()).is_err());
    let other = shell(SessionOptions::new("update")).unwrap();
    manager.close(other.id).unwrap();
    drop(pty);
    let pty = reserve();
    manager.close_all().unwrap();
    let current = reserve();
    assert!(pty.launch(|| Ok(())).is_err());
    assert!(shell(options.clone()).is_err());
    let id = current.launch(|| Ok(())).unwrap().id;
    manager.close(id).unwrap();
    manager.close(shell(options).unwrap().id).unwrap();
}
