use super::*;
use std::{
    os::unix::fs::{PermissionsExt, symlink},
    sync::Arc,
};

// Exercise the real macOS process supervisor and command identity without
// credentials, a network connection, or an installed cloudflared client.
#[cfg(test)]
fn fixture(root: &Path) -> PathBuf {
    let source = root.join("fixture.c");
    fs::write(
        &source,
        r#"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <signal.h>
#include <unistd.h>

static volatile sig_atomic_t interrupts;
static void interrupted(int signal) { ++interrupts; }
int main(int argc, char **argv) {
    if (argc != 4 || strcmp(argv[1],"tunnel") || strcmp(argv[2],"--no-autoupdate")
        || strcmp(argv[3],"run") || access("./fixture.c", F_OK)) return 2;
    const char *mode = getenv("TUNNEL_TOKEN");
    if (!mode) return 3;
    signal(SIGINT, interrupted);
    fputs("started\n", stdout);
    fflush(stdout);
    if (!strcmp(mode,"early")) { fputs("bad request\n", stderr); return 42; }
    if (!strcmp(mode,"collision")) fclose(fopen("one.pid", "w"));
    while (!interrupts) usleep(20000);
    if (!strcmp(mode, "slow")) sleep(31);
    if (!strcmp(mode, "retry")) {
        fclose(fopen("caught", "w"));
        while (interrupts < 2) usleep(20000);
    }
    return 0;
}
"#,
    )
    .unwrap();
    let bin = root.join("fake cloudflared");
    assert!(
        Command::new("/usr/bin/cc")
            .arg(source)
            .arg("-o")
            .arg(&bin)
            .status()
            .unwrap()
            .success()
    );
    bin
}

fn lease() -> Lease {
    Box::new(|| Ok(()))
}

#[test]
fn timeout_keeps_pid_and_lease_retry_is_instance_bound() -> Result<()> {
    assert_eq!(STOP_TIMEOUT, Duration::from_secs(40));
    let dir = tempfile::tempdir()?;
    let root = &dir.path().canonicalize()?;
    let bin = fixture(root);
    let mut one = Runtime::default();
    let mut two = Runtime::default();
    let retained = Arc::new(());
    let holder = retained.clone();
    let pid = one.start(
        root,
        "one",
        &bin,
        "retry",
        Box::new(move || {
            let _keep = &holder;
            Ok(())
        }),
    )?;
    let other = two.start(root, "two", &bin, "fast", lease())?;
    assert_ne!(pid, other);
    assert_eq!(one.start(root, "one", &bin, "fast", lease())?, pid);
    let record = root.join("one.pid");
    for name in ["one.pid", "one-error.log", "one-out.log"] {
        assert_eq!(
            fs::metadata(root.join(name))?.permissions().mode() & 0o077,
            0
        );
    }
    assert_eq!(
        one.stop_for(Duration::from_millis(500)).unwrap_err().code,
        "stopTimeout"
    );
    assert!(root.join("caught").is_file());
    assert_eq!(Arc::strong_count(&retained), 2);
    assert_eq!(one.pid()?, Some(pid));
    assert_eq!(fs::read_to_string(&record)?, pid.to_string());
    let start = Instant::now();
    one.stop()?;
    assert!(start.elapsed() < Duration::from_secs(10));
    assert_eq!(one.pid()?, None);
    assert_eq!(Arc::strong_count(&retained), 1);
    assert!(!record.exists());
    one.stop()?;
    assert_eq!(two.pid()?, Some(other));
    fs::write(root.join("two.pid"), "12345")?;
    two.stop()?;
    assert_eq!(fs::read_to_string(root.join("two.pid"))?, "12345");
    Ok(())
}

#[test]
fn rejected_lease_foreign_log_early_exit_and_pid_collision() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = &dir.path().canonicalize()?;
    let bin = fixture(root);
    let mut one = Runtime::default();
    let log = root.join("one-error.log");
    fs::write(&log, "prior")?;
    assert!(
        one.start(
            root,
            "one",
            &bin,
            "early",
            Box::new(|| Err(Error::new("selection", "changed")))
        )
        .is_err()
    );
    assert_eq!(fs::read_to_string(&log)?, "prior");
    let out = root.join("one-out.log");
    symlink(&log, &out)?;
    assert!(one.start(root, "one", &bin, "early", lease()).is_err());
    assert_eq!(fs::read_to_string(&log)?, "prior");
    fs::remove_file(out)?;
    let error = one.start(root, "one", &bin, "early", lease()).unwrap_err();
    assert!(error.message.contains("one-error.log"));
    assert_eq!(fs::read_to_string(&log)?, "bad request\n");
    assert_eq!(one.pid()?, None);
    assert!(!root.join("one.pid").exists());
    assert!(one.start(root, "one", &bin, "collision", lease()).is_err());
    assert_eq!(one.pid()?, None);
    assert!(!one.service.has_child());
    assert_eq!(fs::read_to_string(root.join("one.pid"))?, "");
    Ok(())
}

#[test]
#[ignore = "real 31-second drain from cloudflare-tunnel-stop-test.ts"]
fn delayed_interrupt_keeps_receipt_for_over_thirty_seconds() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = &dir.path().canonicalize()?;
    let bin = fixture(root);
    let mut one = Runtime::default();
    let pid = one.start(root, "one", &bin, "slow", lease())?;
    let record = root.join("one.pid");
    let start = Instant::now();
    thread::scope(|scope| -> Result<()> {
        let stopping = scope.spawn(|| one.stop());
        thread::sleep(Duration::from_secs(30));
        assert!(!stopping.is_finished());
        assert_eq!(fs::read_to_string(&record)?, pid.to_string());
        stopping.join().unwrap()
    })?;
    assert!(start.elapsed() >= Duration::from_secs(31));
    assert!(!record.exists());
    assert_eq!(one.pid()?, None);
    one.stop()
}
