//! Both real providers must follow one deadline across the parallel batch route.
#![cfg(unix)]

use flyenv_application::AppContext;
use flyenv_platform::scan::with_deadline;
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    process::Command,
    thread,
    time::{Duration, Instant},
};

#[test]
fn combined_scan_uses_one_deadline_and_releases_both_children() {
    const FIXTURE: &str = "FLYENV_TEST_BATCH_BUDGET";
    let Some(root) = std::env::var_os(FIXTURE).map(PathBuf::from) else {
        let root = tempfile::tempdir().unwrap();
        let scans = root.path().join("candidates");
        fs::create_dir(&scans).unwrap();
        for name in ["nginx", "redis-server"] {
            let path = scans.join(name);
            fs::write(
                &path,
                "#!/bin/sh\n/bin/sleep 10 & echo $! > \"$0.child\"\nwait\n",
            )
            .unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let result = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "combined_scan_uses_one_deadline_and_releases_both_children",
                "--nocapture",
            ])
            .env(FIXTURE, root.path())
            .env("FLYENV_ARCH_REDIS", "1")
            .env("FLYENV_DATA_ROOT", root.path().join("legacy"))
            .env("HOME", root.path())
            .env("PATH", "/usr/bin:/bin")
            .status()
            .unwrap();
        assert!(result.success());
        return;
    };
    let app = AppContext::open(root.join("data")).unwrap();
    let scans = root.join("candidates");
    let started = Instant::now();
    let query = json!({"mode":"refresh","targets":[{"module":"nginx","dirs":[scans]},{"module":"redis","dirs":[scans]}]});
    let result = with_deadline(started + Duration::from_secs(3), || {
        app.request("application.installed", &query.to_string())
    })
    .unwrap();
    let elapsed = started.elapsed();
    let rows: Vec<Value> = serde_json::from_str(&result).unwrap();
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .all(|row| row["state"] == "failed" && row["error"].is_object()),
        "{rows:?}"
    );
    assert!(elapsed < Duration::from_millis(4800), "{elapsed:?}");
    for name in ["nginx", "redis-server"] {
        assert_reaped(&scans.join(format!("{name}.child")));
    }
    eprintln!("nginx + redis batch expired in {elapsed:?}; both probe descendants exited");
    // A different directory list supersedes the old request before waiting for
    // its provider to release module state. A previous request's own 5s cap
    // must not become the wait time of the new one.
    let marker = scans.join("nginx.child");
    fs::remove_file(&marker).unwrap();
    let fast = root.join("fast");
    fs::create_dir(&fast).unwrap();
    let fast_bin = fast.join("nginx");
    fs::write(
        &fast_bin,
        "#!/bin/sh\necho 'nginx version: nginx/88.4.1' >&2\n",
    )
    .unwrap();
    fs::set_permissions(&fast_bin, fs::Permissions::from_mode(0o755)).unwrap();
    thread::scope(|scope| {
        let old = scope.spawn(|| app.request("nginx.scan", &json!({"dirs":[scans]}).to_string()));
        let limit = Instant::now() + Duration::from_secs(4);
        while !marker.is_file() {
            assert!(Instant::now() < limit, "old version probe did not start");
            thread::sleep(Duration::from_millis(20));
        }
        let start = Instant::now();
        let list = app
            .request("nginx.scan", &json!({"dirs":[fast]}).to_string())
            .unwrap();
        let rows: Vec<Value> = serde_json::from_str(&list).unwrap();
        assert!(rows.iter().any(|row| row["version"] == "88.4.1"));
        assert_eq!(old.join().unwrap().unwrap_err().code, "superseded");
        assert!(
            start.elapsed() < Duration::from_secs(4),
            "fresh query waited for the old command timeout"
        );
        assert_reaped(&marker);
        eprintln!(
            "directory-change supersession returned the new version in {:?}",
            start.elapsed()
        );
    });
    app.shutdown().unwrap();
}

fn assert_reaped(marker: &std::path::Path) {
    let pid = fs::read_to_string(marker).unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    while !Command::new("ps")
        .args(["-o", "pid=", "-p", pid.trim()])
        .output()
        .unwrap()
        .stdout
        .is_empty()
    {
        assert!(
            Instant::now() < deadline,
            "descendant survived scan cleanup"
        );
        thread::sleep(Duration::from_millis(20));
    }
}
