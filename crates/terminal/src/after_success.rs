//! Local managed PTYs only. No package manager or installed runtime is touched.
use super::*;
use std::{
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

const TIMEOUT: Duration = Duration::from_secs(8);

fn launch(manager: &TerminalManager, script: &str, work: AfterSuccess) -> Result<u64, String> {
    let command = CommandSpec {
        program: Program::Executable {
            path: "/bin/sh".into(),
            args: vec!["-c".into(), script.into()],
        },
        ..Default::default()
    };
    let reservation =
        manager.reserve_managed(SessionOptions::new("fixture"), "package", command)?;
    Ok(reservation.after_success(work).launch(|| Ok(()))?.id)
}

fn wait_for(
    manager: &TerminalManager,
    id: u64,
    ready: impl Fn(&TerminalBatch) -> bool,
) -> Result<TerminalBatch, String> {
    let deadline = Instant::now() + TIMEOUT;
    loop {
        let result = manager.read(id, 0)?;
        if ready(&result) {
            return Ok(result);
        }
        if Instant::now() >= deadline {
            return Err(format!("PTY timed out: {result:?}"));
        }
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn successful_command_retains_ownership_until_copy_ends() -> Result<(), String> {
    let manager = TerminalManager::default();
    let (start, started) = mpsc::channel();
    let (release, gate) = mpsc::channel();
    let id = launch(
        &manager,
        "printf 'installed'",
        Box::new(move || {
            start.send(()).map_err(|e| e.to_string())?;
            gate.recv_timeout(TIMEOUT).map_err(|e| e.to_string())
        }),
    )?;
    // No polling client is attached. The background watcher must still run the work.
    started.recv_timeout(TIMEOUT).map_err(|e| e.to_string())?;
    let options = SessionOptions::new("fixture");
    assert_eq!(manager.running(id)?, Some(true));
    assert_eq!(
        manager.existing(&options, "package")?.map(|s| s.id),
        Some(id)
    );
    assert!(
        manager
            .reserve_managed(options, "other", CommandSpec::default())
            .is_err()
    );
    let pending = wait_for(&manager, id, |batch| batch.data.contains("installed"))?;
    assert!(!pending.finished);
    assert!(pending.code.is_none());
    // An interrupt after the tree settled cannot cancel or replay a local copy.
    manager.write(id, "\x03")?;
    assert_eq!(manager.running(id)?, Some(true));
    release.send(()).map_err(|e| e.to_string())?;
    let done = wait_for(&manager, id, |batch| batch.finished)?;
    assert_eq!(done.code, Some(0));
    assert!(done.postprocess_error.is_none() && !done.canceled);
    assert_eq!(manager.running(id)?, Some(false));
    assert_eq!(manager.close(id)?.code, Some(0));
    assert_eq!(manager.running(id)?, None);
    Ok(())
}

#[test]
fn failed_copy_preserves_successful_exit_and_separate_receipt() -> Result<(), String> {
    let manager = TerminalManager::default();
    let id = launch(&manager, "exit 0", Box::new(|| Err("copy failed".into())))?;
    let done = wait_for(&manager, id, |batch| batch.finished)?;
    for batch in [done, manager.read(id, 0)?, manager.close(id)?] {
        assert_eq!(batch.code, Some(0));
        assert!(!batch.canceled);
        assert!(batch.error.is_none());
        assert_eq!(batch.postprocess_error.as_deref(), Some("copy failed"));
    }
    Ok(())
}

#[test]
fn failed_or_canceled_commands_never_run_the_success_callback() -> Result<(), String> {
    let manager = TerminalManager::default();
    for (script, code) in [
        ("exit 7", 7),
        ("trap 'exit 0' TERM; echo ready; /bin/sleep 5", 0),
    ] {
        let (send, recv) = mpsc::channel();
        let id = launch(
            &manager,
            script,
            Box::new(move || send.send(()).map_err(|e| e.to_string())),
        )?;
        if code == 0 {
            wait_for(&manager, id, |batch| batch.data.contains("ready"))?;
            manager.write(id, "\x03")?;
        }
        let done = wait_for(&manager, id, |batch| batch.finished)?;
        assert_eq!(done.code, Some(code));
        assert_eq!(done.canceled, code == 0);
        assert!(done.postprocess_error.is_none());
        manager.close(id)?;
        assert_eq!(recv.try_recv(), Err(mpsc::TryRecvError::Disconnected));
    }
    Ok(())
}

#[test]
fn close_and_shutdown_wait_for_work_after_success() -> Result<(), String> {
    for shutdown in [false, true] {
        let manager = TerminalManager::default();
        let (start, started) = mpsc::channel();
        let (release, gate) = mpsc::channel();
        let id = launch(
            &manager,
            "exit 0",
            Box::new(move || {
                start.send(()).map_err(|e| e.to_string())?;
                gate.recv_timeout(TIMEOUT).map_err(|e| e.to_string())
            }),
        )?;
        started.recv_timeout(TIMEOUT).map_err(|e| e.to_string())?;
        thread::scope(|threads| -> Result<(), String> {
            let closing = threads.spawn(|| {
                if shutdown {
                    manager.close_all()
                } else {
                    let done = manager.close(id)?;
                    assert!(!done.canceled && done.postprocess_error.is_none());
                    assert_eq!(done.code, Some(0));
                    Ok(())
                }
            });
            let deadline = Instant::now() + TIMEOUT;
            while manager.lifecycle.try_lock().is_ok() {
                assert!(!closing.is_finished() && Instant::now() < deadline);
                thread::sleep(Duration::from_millis(10));
            }
            assert_eq!(manager.running(id)?, Some(true));
            assert!(manager.read(id, 0)?.code.is_none());
            release.send(()).map_err(|e| e.to_string())?;
            closing.join().map_err(|_| "close panicked".to_string())?
        })?;
        assert_eq!(manager.running(id)?, None);
    }
    Ok(())
}
