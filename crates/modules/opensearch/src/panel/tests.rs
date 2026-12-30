use super::*;
use std::{io::Read, net::TcpListener, os::unix::fs::symlink};

fn instance(root: &Path) -> Backend {
    Backend {
        bin: root.join("OS 本地/bin/opensearch"),
        pid: 56,
        version: "3.9.0".into(),
        config: root.to_owned(),
    }
}

#[test]
fn verifies_backend_config_before_opening_network() -> Result<()> {
    assert_eq!(config::backend("# empty")?, 9200);
    assert_eq!(config::backend("http:\n  port: '9260-9299'")?, 9260);
    assert_eq!(
        config::backend(
            "http.port: 9217\nplugins.security.disabled: true\nplugins.security.ssl.http.enabled: true"
        )?,
        9217
    );
    for text in [
        "plugins.security.ssl.http.enabled: true",
        "plugins:\n  security:\n    ssl:\n      http:\n        enabled: true",
    ] {
        assert_eq!(
            config::backend(text).unwrap_err().code,
            "dashboardsTlsUnsupported"
        );
    }
    for text in [
        "http.port: 0",
        "http.port: -1",
        "http.port: 65536",
        "http.port: invalid",
        "http.port: [",
    ] {
        assert!(config::backend(text).is_err());
    }
    Ok(())
}

#[test]
fn preserves_custom_settings_and_replaces_conflicting_multiline_lists() -> Result<()> {
    let flat = "# keep\nserver.host: remote\nlogging.silent: true # local preference\n";
    let clean = config::build(flat, Path::new("/tmp"), 5623, 9217)?;
    assert!(clean.starts_with("# keep\nlogging.silent: true # local preference\n"));
    let input = "# keep\nserver:\n  host: 0.0.0.0\n  name: test\nopensearch.hosts:\n  - https://example.invalid\nopensearch.ssl.verificationMode: none\nopensearch_security:\n  foo: bar\nlogging.dest: old\nlogging.silent: true\n";
    let rendered = config::build(input, Path::new("/private/tmp/临时 \"data\""), 5623, 9217)?;
    let value: serde_yaml_ng::Value = serde_yaml_ng::from_str(&rendered).unwrap();
    assert_eq!(value["server"]["name"], "test");
    assert_eq!(value["server.host"], "127.0.0.1");
    assert_eq!(value["server.port"], 5623);
    assert_eq!(value["opensearch.hosts"][0], "http://127.0.0.1:9217");
    assert_eq!(value["logging.silent"], true);
    assert!(
        !rendered.contains("example.invalid")
            && !rendered.contains("verificationMode")
            && !rendered.contains("opensearch_security")
    );
    assert!(rendered.contains("# keep"));
    assert_eq!(
        rendered,
        config::build(
            &rendered,
            Path::new("/private/tmp/临时 \"data\""),
            5623,
            9217
        )?
    );
    assert!(config::build("server: [", Path::new("/tmp"), 1, 2).is_err());
    Ok(())
}

#[test]
fn valid_identity_uses_installation_and_bin_not_pid_or_epoch() -> Result<()> {
    let mut sample = instance(Path::new("/tmp"));
    let id = sample.key()?;
    assert_eq!(id.len(), 20);
    sample.pid += 1;
    assert_eq!(id, sample.key()?);
    sample.bin = PathBuf::from("/tmp/Other/bin/opensearch");
    assert_ne!(id, sample.key()?);
    sample.version = "../../3.9.0".into();
    assert!(sample.key().is_err());
    Ok(())
}

#[test]
fn stale_epoch_cancels_even_after_an_independent_owner_releases_its_lock() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let dir = coordination::directory(
        &coordination::directory(&root, "opensearch-dashboards")?,
        ".coordination",
    )?;
    let old = coordination::generation(&dir)?;
    let lock = coordination::acquire(&dir, "software-3.9.0", || Ok(()))?;
    let count = std::cell::Cell::new(0);
    let waiting = coordination::acquire(&dir, "software-3.9.0", || {
        count.set(count.get() + 1);
        if count.get() > 2 {
            Err(cancelled())
        } else {
            Ok(())
        }
    });
    assert_eq!(waiting.unwrap_err().code, "dashboardsOpenCancelled");
    drop(lock);
    let _newlock = coordination::acquire(&dir, "software-3.9.0", || Ok(()))?;
    drop(coordination::invalidate(&root)?);
    assert_ne!(old, coordination::generation(&dir)?);
    let panel = Panel::default();
    assert_eq!(
        panel
            .open(&root, &instance(&root), &old, || Ok(()))
            .unwrap_err()
            .code,
        "dashboardsOpenCancelled"
    );
    assert_eq!(panel.progress()?, "");
    panel.stop()?;
    Ok(())
}

#[test]
fn generation_lock_and_instance_directory_refuse_redirection() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let target = root.join("other");
    fs::write(&target, b"untouched")?;
    for name in ["generation", "lifecycle.lock", "instances"] {
        symlink(&target, root.join(name))?;
    }
    assert!(coordination::generation(&root).is_err());
    assert!(coordination::acquire(&root, "lifecycle", || Ok(())).is_err());
    assert!(coordination::directory(&root, "instances").is_err());
    assert_eq!(fs::read(&target)?, b"untouched");
    Ok(())
}

#[test]
fn authentication_redirect_and_version_errors_are_terminal() -> Result<()> {
    let other = r#"{"version":{"number":"2.0.0"}}"#;
    for (status, body, expected) in [
        (401, other, "dashboardsAuthUnsupported"),
        (403, other, "dashboardsAuthUnsupported"),
        (302, other, "dashboardsBackendUnavailable"),
        (200, "{}", "dashboardsBackendUnavailable"),
        (
            200,
            r#"{"version":{"number":3}}"#,
            "dashboardsBackendUnavailable",
        ),
        (200, other, "dashboardsVersionMismatch"),
    ] {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let port = listener.local_addr()?.port();
        let response = thread::spawn(move || -> io::Result<()> {
            let (mut stream, peer) = listener.accept()?;
            assert!(peer.ip().is_loopback());
            stream.set_read_timeout(Some(Duration::from_secs(2)))?;
            let mut buf = [0; 1024];
            let bytes = stream.read(&mut buf)?;
            assert!(buf[..bytes].starts_with(b"GET / "));
            write!(
                stream,
                "HTTP/1.1 {status} Status\r\nConnection: close\r\nLocation: http://127.0.0.1:{port}/redirect\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            )
        });
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        fs::write(root.join("opensearch.yml"), format!("http.port: {port}"))?;
        let panel = Panel::default();
        let err = panel
            .prepare(&root, &instance(&root), || Ok(()))
            .unwrap_err();
        assert_eq!(err.code, expected);
        if expected == "dashboardsVersionMismatch" {
            assert!(err.message.contains("3.9.0") && err.message.contains("2.0.0"));
        } else if expected == "dashboardsBackendUnavailable" {
            assert!(err.message.contains(&format!("HTTP {status}")));
        }
        response.join().unwrap()?;
        assert_eq!(panel.progress()?, "");
    }
    Ok(())
}

#[test]
fn stop_fences_queued_preparations_and_releases_the_runtime() -> Result<()> {
    use std::sync::{
        Barrier,
        atomic::{AtomicUsize, Ordering},
    };
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let backend = instance(&root);
    fs::write(root.join("opensearch.yml"), "http.port: invalid")?;
    let panel = Panel::default();
    let checks = AtomicUsize::new(0);
    let gate = Barrier::new(2);
    thread::scope(|s| -> Result<()> {
        let leader = s.spawn(|| {
            panel.prepare(&root, &backend, || {
                if checks.fetch_add(1, Ordering::Relaxed) == 1 {
                    gate.wait();
                    let end = Instant::now() + Duration::from_secs(2);
                    while lock(&panel.state)?.pending_stops == 0 {
                        if Instant::now() >= end {
                            return Err(invalid());
                        }
                        thread::sleep(Duration::from_millis(5));
                    }
                }
                Ok(())
            })
        });
        gate.wait();
        let follower = s.spawn(|| panel.prepare(&root, &backend, || Ok(())));
        let until = Instant::now() + Duration::from_secs(1);
        while Instant::now() < until {
            if lock(&panel.state)?
                .flights
                .values()
                .any(|entry| Arc::strong_count(entry) >= 3)
            {
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
        panel.stop()?;
        for join in [leader, follower] {
            assert_eq!(
                join.join().unwrap().unwrap_err().code,
                "dashboardsOpenCancelled"
            );
        }
        Ok(())
    })?;
    assert!(lock(&panel.state)?.flights.is_empty() && lock(&panel.running)?.is_none());
    assert_eq!(panel.progress()?, "");
    assert_eq!(
        panel.prepare(&root, &backend, || Ok(())).unwrap_err().code,
        "dashboardsBackendPortInvalid"
    );
    Ok(())
}

#[test]
fn stop_does_not_claim_processes_named_by_persisted_dashboard_records() -> Result<()> {
    use std::process::Command;
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let backend = instance(&root);
    let instances = root.join("opensearch-dashboards/instances");
    let dir = instances.join(backend.key()?);
    let forged = instances.join("not-this-instance");
    fs::create_dir_all(&dir)?;
    fs::create_dir(&forged)?;
    let panel = Panel::default();
    lock(&panel.state)?.root = Some(root.clone());
    let mut child = Command::new("/bin/sleep").arg("30").spawn()?;
    let pid = child.id().to_string();
    let record = serde_json::json!({
        "typeFlag":"opensearch", "path":backend.install()?, "bin":backend.bin,
        "version":backend.version, "pid":pid, "dashboard":{
            "version":backend.version, "backendBin":backend.bin, "backendPath":backend.install()?,
            "backendPid":backend.pid.to_string(), "entry":dir.join("launch.cjs"), "nodeBin":root.join("node"),
            "configPath":dir.join("opensearch_dashboards.yml"), "dataPath":dir.join("data"),
            "logPath":dir.join("logs"), "pidPath":dir.join("dashboards.pid"), "port":5601
        }
    }).to_string();
    let result = (|| -> Result<bool> {
        fs::write(dir.join("instance.json"), &record)?;
        fs::write(dir.join("dashboards.pid"), &pid)?;
        fs::write(
            forged.join("instance.json"),
            format!(r#"{{"pid":"{pid}"}}"#),
        )?;
        panel.stop()?;
        thread::sleep(Duration::from_millis(100));
        Ok(child.try_wait()?.is_none()
            && fs::read_to_string(dir.join("instance.json"))? == record
            && fs::read_to_string(dir.join("dashboards.pid"))? == pid
            && forged.join("instance.json").exists())
    })();
    let _ = child.kill();
    child.wait()?;
    assert!(result?);
    Ok(())
}
