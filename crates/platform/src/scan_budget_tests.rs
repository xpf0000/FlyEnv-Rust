//! Real subprocess checks for the shared queue/traversal/probe deadline.
use super::*;
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    thread,
};

fn delayed_probe(dir: &Path) -> io::Result<PathBuf> {
    let probe = dir.join("probe");
    fs::write(
        &probe,
        "#!/bin/sh\nsleep 12 & echo $! > \"${0%/*}/descendant\"\nwait\n",
    )?;
    fs::set_permissions(&probe, fs::Permissions::from_mode(0o755))?;
    Ok(probe)
}

fn assert_reaped(dir: &Path) -> io::Result<()> {
    let pid = fs::read_to_string(dir.join("descendant"))?;
    let deadline = Instant::now() + Duration::from_secs(2);
    while !Command::new("ps")
        .args(["-o", "pid=", "-p", pid.trim()])
        .output()?
        .stdout
        .is_empty()
    {
        assert!(
            Instant::now() < deadline,
            "scan descendant survived cleanup"
        );
        thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}

#[test]
fn queue_time_reduces_the_running_candidate_budget() {
    let slots = Slots {
        active: Mutex::new(0),
        changed: Condvar::new(),
    };
    let controls: [ScanControl; 3] = Default::default();
    // Prepare the filesystem fixture before starting the measured queue wait.
    let dir = tempfile::tempdir().unwrap();
    let probe = delayed_probe(dir.path()).unwrap();
    let started = Instant::now();
    let deadline = started + Duration::from_secs(3);
    let first = slots.acquire(&controls[0], 0, deadline).unwrap();
    let _second = slots.acquire(&controls[1], 0, deadline).unwrap();
    thread::scope(|scope| {
        scope.spawn(|| {
            thread::sleep(Duration::from_millis(1200));
            drop(first);
        });
        let permit = slots.acquire(&controls[2], 0, deadline).unwrap();
        // Use the system interpreter so measuring the candidate deadline doesn't
        // also measure macOS's first execution of a new temporary executable.
        let error = permit
            .version_output(Path::new("/bin/sh"), probe.to_str().unwrap())
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
    });
    let elapsed = started.elapsed();
    assert!(
        elapsed < Duration::from_millis(4000),
        "candidate reset deadline: {elapsed:?}"
    );
    assert_reaped(dir.path()).unwrap();
    eprintln!("queue + candidate elapsed {elapsed:?}, descendant reaped");
}

#[test]
fn replaced_scan_interrupts_package_query_and_reaps_its_descendant() {
    let control = ScanControl::default();
    let permit = control.start().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let probe = delayed_probe(dir.path()).unwrap();
    let started = Instant::now();
    thread::scope(|scope| {
        let query = scope.spawn(|| {
            permit.command_output(
                Command::new(&probe).current_dir(dir.path()).arg("--cellar"),
                Duration::from_secs(8),
            )
        });
        while !dir.path().join("descendant").is_file() {
            assert!(
                started.elapsed() < Duration::from_secs(3),
                "query did not start"
            );
            thread::sleep(Duration::from_millis(10));
        }
        let _replacement = control.start().unwrap();
        assert_eq!(
            query.join().unwrap().unwrap_err().kind(),
            io::ErrorKind::Interrupted
        );
    });
    let elapsed = started.elapsed();
    assert!(
        elapsed < Duration::from_secs(3),
        "query ignored supersession: {elapsed:?}"
    );
    assert_reaped(dir.path()).unwrap();
    eprintln!("superseded package query elapsed {elapsed:?}, descendant reaped");
}
