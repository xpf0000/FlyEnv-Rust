//! Isolated module operations. The opt-in tests require local 1.18.3 and 1.17.1 binaries.
#![cfg(target_os = "macos")]
use flyenv_module_api::{
    module::{ConfigProvider, InstallationProvider, LogProvider, ServiceProvider, SoftwareModule},
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{Phase, ServiceAction::*},
};
use flyenv_qdrant::QdrantModule;
use std::{
    env, fs,
    net::TcpListener,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};
fn instance(root: &Path) -> QdrantModule {
    QdrantModule::new(
        root,
        Arc::new(flyenv_platform::version_cache::VersionCache::new(
            root.into(),
        )),
        Arc::default(),
    )
    .unwrap()
}
fn select(m: &QdrantModule, path: &Path) {
    m.save_preferences(VersionPreferences {
        selected: path.display().to_string(),
        ..Default::default()
    })
    .unwrap();
}
fn bin(dir: &Path, version: &str) -> PathBuf {
    fs::create_dir_all(dir).unwrap();
    fs::create_dir_all(dir.join("static")).unwrap();
    fs::write(dir.join("static/index.html"), "fixture").unwrap();
    let path = dir.join("qdrant");
    fs::write(
        &path,
        format!(
            r#"#!/bin/sh
if [ "$1" = --version ]; then
echo p >> "$0.calls"
echo 'qdrant {version}'
exit
fi
[ "$#" = 0 ] && [ "$PWD" = "${{0%/*}}" ] && echo current-failure >&2
exit 42
"#
        ),
    )
    .unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    path
}
fn dashboard(m: &QdrantModule, path: &Path) -> flyenv_shared::Result<Option<String>> {
    let call = m
        .operations()
        .into_iter()
        .find(|o| o.name == "dashboardUrl")
        .unwrap();
    let result = call.invoke(&serde_json::json!({"bin":path}).to_string())?;
    Ok(serde_json::from_str(&result).unwrap())
}
#[test]
fn discovery_cache_keeps_distinct_paths_and_reprobes_failures() {
    if let Some(root) = env::var_os("FLYENV_QDRANT_CACHE_FIXTURE") {
        let root = PathBuf::from(root);
        let dirs = ["a", "b", "c"].map(|d| root.join(d));
        let report = instance(&root)
            .scan_report_in_batch(&dirs, &Default::default())
            .unwrap();
        assert!(
            report
                .issues
                .iter()
                .any(|i| i.bin == dirs[2].join("qdrant"))
        );
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let dirs = ["a", "b", "c"].map(|p| root.join(p));
    let bins = [
        bin(&dirs[0], "1.17.1"),
        bin(&dirs[1], "1.17.1"),
        bin(&dirs[2], "invalid"),
    ];
    {
        let m = instance(&root);
        let report = m.scan_report_in_batch(&dirs, &Default::default()).unwrap();
        assert_eq!(
            report
                .items
                .iter()
                .filter(|r| bins.contains(&r.bin))
                .count(),
            2
        );
        assert!(report.issues.iter().any(|i| i.bin == bins[2]));
    }
    // Open a fresh process to verify that only successful probes survive a restart.
    assert!(
        Command::new(env::current_exe().unwrap())
            .env("FLYENV_QDRANT_CACHE_FIXTURE", &root)
            .args([
                "--exact",
                "discovery_cache_keeps_distinct_paths_and_reprobes_failures"
            ])
            .status()
            .unwrap()
            .success()
    );
    for (i, p) in bins.iter().enumerate() {
        assert_eq!(
            fs::read_to_string(p.with_extension("calls"))
                .unwrap()
                .lines()
                .count(),
            if i == 2 { 2 } else { 1 }
        );
    }
    bin(&dirs[0], "1.18.3.3");
    let rows = instance(&root).scan(&dirs).unwrap();
    assert_eq!(
        rows.iter().find(|r| bins.contains(&r.bin)).unwrap().version,
        "1.18.3.3"
    );
}
#[test]
fn only_launch_fills_missing_files_and_revisions_are_bound_to_the_install() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let m = instance(&root);
    let dirs = ["a", "b"].map(|s| root.join(s));
    let a = bin(&dirs[0], "1.17.1");
    let b = bin(&dirs[1], "1.17.1");
    m.scan(&dirs).unwrap();
    select(&m, &a);
    assert_eq!(m.read().unwrap_err().code, "missing");
    assert!(m.default_text().unwrap().is_none());
    assert!(!dirs[0].join("config").exists());
    assert_eq!(dashboard(&m, &a).unwrap(), None);
    let cfg = dirs[0].join("config");
    fs::create_dir(&cfg).unwrap();
    fs::write(cfg.join("config.default.yaml"), "# keep default").unwrap();
    let e = m.control(Start, Some(&a)).unwrap_err();
    assert!(e.message.contains("current-failure"), "{}", e.message);
    assert_eq!(m.default_text().unwrap().unwrap(), "# keep default");
    let first = m.read_target(a.to_str().unwrap()).unwrap();
    assert_eq!(first.text, include_str!("../src/template.yaml"));
    assert!(m.read_target(b.to_str().unwrap()).is_err());
    let cfg_b = dirs[1].join("config");
    fs::create_dir(&cfg_b).unwrap();
    fs::write(cfg_b.join("config.yaml"), &first.text).unwrap();
    select(&m, &b);
    let b_doc = m.read().unwrap();
    assert_ne!(b_doc.revision, first.revision);
    assert!(m.save("overwrite", &first.revision).is_err());
    let saved = m
        .save("service:\n  http_port: 16481\n", &b_doc.revision)
        .unwrap();
    assert_eq!(m.control(Start, Some(&b)).unwrap_err().code, "start");
    assert_eq!(m.read().unwrap(), saved);
    assert_eq!(m.default_text().unwrap().unwrap(), first.text);
    fs::write(&saved.path, "external").unwrap();
    assert!(m.save("overwrite", &saved.revision).is_err());
    let cold = m.read().unwrap();
    bin(&dirs[1], "1.18.3");
    m.scan(&dirs).unwrap();
    assert!(m.save("overwrite", &cold.revision).is_err());
    let log = root.join("qdrant/qdrant-1.18.3-start-error.log");
    fs::write(&log, "first").unwrap();
    let old = m.read_log("error", None).unwrap().cursor.unwrap();
    fs::rename(&log, root.join("old")).unwrap();
    fs::write(&log, "second").unwrap();
    assert!(m.clear_confirmed("error", &old.id).is_err());
    let newer = m.read_log("error", Some(&old)).unwrap();
    assert_eq!(newer.text, "second");
    m.clear_confirmed("error", &newer.cursor.unwrap().id)
        .unwrap();
    assert_eq!(fs::read_to_string(log).unwrap(), "");
}

#[test]
fn refuse_unidentified_storage_and_external_configuration() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let m = instance(&root);
    let dir = root.join("installation");
    let a = bin(&dir, "1.17.1");
    m.scan(std::slice::from_ref(&dir)).unwrap();
    select(&m, &a);
    let external = root.join("unknown");
    fs::create_dir(&external).unwrap();
    fs::write(external.join("config.yaml"), "# user").unwrap();
    symlink(&external, dir.join("config")).unwrap();
    assert!(m.read().is_err());
    assert!(m.control(Start, Some(&a)).is_err());
    assert!(!external.join("config.default.yaml").exists());
    fs::remove_file(dir.join("config")).unwrap();
    symlink(&external, dir.join("storage")).unwrap();
    assert!(m.control(Start, Some(&a)).is_err());
    fs::remove_file(dir.join("storage")).unwrap();
    fs::create_dir(dir.join("storage")).unwrap();
    fs::write(dir.join("storage/unknown"), "user").unwrap();
    assert!(m.control(Start, Some(&a)).is_err());
    assert_eq!(
        fs::read_to_string(dir.join("storage/unknown")).unwrap(),
        "user"
    );
    fs::remove_file(dir.join("storage/unknown")).unwrap();
    fs::create_dir_all(dir.join("config")).unwrap();
    fs::write(
        dir.join("config/config.yaml"),
        "storage:\n  storage_path: ../unknown\n",
    )
    .unwrap();
    assert!(m.control(Start, Some(&a)).is_err());
    assert_eq!(
        fs::read_to_string(external.join("config.yaml")).unwrap(),
        "# user"
    );
    fs::write(
        dir.join("config/config.yaml"),
        "storage.storage_path: ./other",
    )
    .unwrap();
    assert_eq!(m.control(Start, Some(&a)).unwrap_err().code, "config");
    assert!(!dir.join("other").exists());
    fs::write(dir.join("config/config.yaml"), "log_level: INFO\n").unwrap();
    for name in ["Local.yaml", "DEVELOPMENT.YAML", "Production.yml"] {
        let path = dir.join("config").join(name);
        fs::write(&path, "storage:\n  storage_path: ./other\n").unwrap();
        assert_eq!(m.control(Start, Some(&a)).unwrap_err().code, "config");
        assert!(!dir.join("other").exists());
        fs::remove_file(path).unwrap();
    }
}

fn request(port: u16, method: &str, path: &str, body: &str) -> serde_json::Value {
    let mut cmd = Command::new("/usr/bin/curl");
    cmd.args([
        "-q",
        "--noproxy",
        "*",
        "-fsS",
        "--max-time",
        "6",
        "-X",
        method,
    ]);
    if !body.is_empty() {
        cmd.args(["-H", "Content-Type: application/json", "--data", body]);
    }
    let out = cmd
        .arg(format!("http://127.0.0.1:{port}{path}"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{:?}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}
fn insert(port: u16, id: u32) {
    assert_eq!(
        request(
            port,
            "PUT",
            "/collections/private",
            r#"{"vectors":{"size":2,"distance":"Dot"}}"#
        )["result"],
        true
    );
    let body = serde_json::json!({"points":[{"id":id,"vector":[0.1,0.2]}]});
    assert_eq!(
        request(
            port,
            "PUT",
            "/collections/private/points?wait=true",
            &body.to_string()
        )["result"]["status"],
        "completed"
    );
}
fn query(port: u16, id: u32) {
    let response = request(
        port,
        "POST",
        "/collections/private/points/query",
        r#"{"query":[0.1,0.2]}"#,
    );
    let points = response["result"]["points"].as_array().unwrap();
    assert_eq!(points.len(), 1);
    assert_eq!(points[0]["id"], id);
}
fn configure(dir: &Path, http: u16, grpc: u16) {
    fs::create_dir_all(dir.join("config")).unwrap();
    let text = include_str!("../src/template.yaml")
        .replace("host: 0.0.0.0", "host: 127.0.0.1")
        .replace("http_port: 6333", &format!("http_port: {http}"))
        .replace("grpc_port: 6334", &format!("grpc_port: {grpc}"))
        .replace("telemetry_disabled: false", "telemetry_disabled: true");
    fs::write(dir.join("config/config.yaml"), text).unwrap();
}
#[test]
#[ignore = "Requires QDRANT_TEST_ROOT containing private 1.17.1 and 1.18.3 releases"]
fn real_versions_keep_independent_vectors_and_recover_the_old_member() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let source = PathBuf::from(env::var_os("QDRANT_TEST_ROOT").unwrap());
    let dirs = ["1.17.1", "1.18.3", "failure"].map(|v| root.join(v));
    let [a, b, _] = dirs.clone().map(|d| d.join("qdrant"));
    let sockets = [(); 3].map(|_| TcpListener::bind("127.0.0.1:0").unwrap());
    let [http, grpc, busy] = sockets.each_ref().map(|s| s.local_addr().unwrap().port());
    for d in &dirs {
        configure(d, http, grpc);
    }
    for d in &dirs[..2] {
        fs::copy(
            source.join(d.file_name().unwrap()).join("qdrant"),
            d.join("qdrant"),
        )
        .unwrap();
    }
    // Preserve unknown contents, including after a dashboard repair provider is attached.
    fs::create_dir(dirs[1].join("static")).unwrap();
    fs::write(dirs[1].join("static/unknown"), "keep").unwrap();
    let assets = source.join("1.17.1/static");
    assert!(
        Command::new("/bin/cp")
            .arg("-R")
            .arg(assets)
            .arg(&dirs[0])
            .status()
            .unwrap()
            .success()
    );
    let fail = bin(&dirs[2], "1.19.0");
    let m = instance(&root);
    let rows = m.scan(&dirs).unwrap();
    for (path, version) in [(&a, "1.17.1"), (&b, "1.18.3")] {
        assert!(rows.iter().any(|r| r.bin == *path && r.version == version));
    }
    select(&m, &a);
    let [s, t, blocker] = sockets;
    drop((s, t));
    let first = m.control(Start, Some(&a)).unwrap();
    assert_eq!(first.state, Phase::Running);
    eprintln!("Qdrant HTTP {http} gRPC {grpc} first {:?}", first.pid);
    assert_eq!(first.pid, m.control(Start, Some(&a)).unwrap().pid);
    std::thread::sleep(std::time::Duration::from_secs(3));
    assert_eq!(m.status().unwrap().pid, first.pid);
    assert_eq!(
        fs::read_to_string(root.join("qdrant/qdrant.pid"))
            .unwrap()
            .trim(),
        first.pid.unwrap().to_string()
    );
    let url = dashboard(&m, &a).unwrap().unwrap();
    assert_eq!(url, format!("http://127.0.0.1:{http}/dashboard"));
    let page = Command::new("/usr/bin/curl")
        .args([
            "-q",
            "--noproxy",
            "*",
            "-fsS",
            "--max-time",
            "4",
            &format!("{url}/"),
        ])
        .output()
        .unwrap();
    assert_eq!(
        page.stdout,
        fs::read(dirs[0].join("static/index.html")).unwrap()
    );
    insert(http, 17);
    query(http, 17);
    let saved = m.read().unwrap();
    let invalid = saved.text.replace("host: 127.0.0.1", "host: 127.0.0.127");
    let changed = m.save(&invalid, &saved.revision).unwrap();
    assert_eq!(
        m.control(
            RestartSaved {
                generation: m.status().unwrap().generation
            },
            Some(&a)
        )
        .unwrap_err()
        .code,
        "listen"
    );
    assert_eq!(m.status().unwrap().pid, first.pid);
    assert_eq!(m.read().unwrap().text, invalid);
    query(http, 17);
    m.save(&saved.text, &changed.revision).unwrap();
    configure(&dirs[1], http, busy);
    assert_eq!(m.control(Start, Some(&b)).unwrap_err().code, "listen");
    assert_eq!(m.status().unwrap().pid, first.pid);
    drop(blocker);
    configure(&dirs[1], http, grpc);
    fs::write(
        root.join("qdrant/qdrant-1.19.0-start-error.log"),
        "previous-error\n",
    )
    .unwrap();
    let error = m.control(Start, Some(&fail)).unwrap_err();
    assert!(
        error.message.contains("current-failure") && !error.message.contains("previous-error"),
        "{}",
        error.message
    );
    let recovered = m.status().unwrap();
    assert_eq!(recovered.state, Phase::Running);
    assert_ne!(recovered.pid, first.pid);
    query(http, 17);
    let second = m.control(Start, Some(&b)).unwrap();
    assert!(second.error.is_none());
    assert_eq!(
        fs::read_to_string(dirs[1].join("static/unknown")).unwrap(),
        "keep"
    );
    assert_eq!(second.bin.as_deref(), Some(b.as_path()));
    assert!(
        fs::read_to_string(root.join("qdrant/qdrant-1.18.3-start-error.log"))
            .unwrap()
            .contains("Web UI")
    );
    assert!(dashboard(&m, &a).is_err());
    assert_eq!(dashboard(&m, &b).unwrap().unwrap(), url);
    assert!(
        m.control(
            RestartSaved {
                generation: recovered.generation
            },
            Some(&a)
        )
        .is_err()
    );
    assert!(m.control(Stop, Some(&a)).is_err());
    assert_eq!(m.status().unwrap().pid, second.pid);
    insert(http, 18);
    query(http, 18);
    let third = m
        .control(
            RestartSaved {
                generation: second.generation,
            },
            Some(&b),
        )
        .unwrap();
    query(http, 18);
    eprintln!(
        "Recovered {:?} switched {:?} saved {:?}",
        recovered.pid, second.pid, third.pid
    );
    for name in [
        "storage",
        "storage/raft_state.json",
        "storage/collections",
        "snapshots",
    ] {
        let p = dirs[0].join(name);
        let moved = root.join("moved");
        fs::rename(&p, &moved).unwrap();
        if moved.is_dir() {
            fs::create_dir(&p).unwrap();
        }
        assert!(m.control(Start, Some(&a)).is_err());
        assert_eq!(m.status().unwrap().pid, third.pid);
        if moved.is_dir() {
            fs::remove_dir(&p).unwrap();
        }
        fs::rename(moved, p).unwrap();
    }
    let restored = m.control(Start, Some(&a)).unwrap();
    query(http, 17);
    m.control(Stop, None).unwrap();
    assert_eq!(dashboard(&m, &a).unwrap(), None);
    assert!(!root.join("qdrant/qdrant.pid").exists());
    drop(m);
    let m = instance(&root);
    m.scan(&dirs).unwrap();
    let reopened = m.control(StartVersion, Some(&b)).unwrap();
    query(http, 18);
    eprintln!("Restored {:?} reopened {:?}", restored.pid, reopened.pid);
    m.shutdown().unwrap();
    for port in [http, grpc] {
        assert!(std::net::TcpStream::connect(("127.0.0.1", port)).is_err());
    }
    for d in &dirs {
        assert!(
            fs::read_dir(d).unwrap().all(|e| !e
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".sh"))
        );
    }
}

#[test]
#[ignore = "Requires QDRANT_TEST_ROOT containing 1.18.3/qdrant"]
fn first_bind_failure_does_not_lock_out_a_corrected_configuration() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let dir = root.join("isolated");
    let bin = dir.join("qdrant");
    let sockets = [(); 2].map(|_| TcpListener::bind("127.0.0.1:0").unwrap());
    let [http, grpc] = sockets.each_ref().map(|s| s.local_addr().unwrap().port());
    configure(&dir, http, grpc);
    fs::copy(
        PathBuf::from(env::var_os("QDRANT_TEST_ROOT").unwrap()).join("1.18.3/qdrant"),
        &bin,
    )
    .unwrap();
    fs::create_dir(dir.join("static")).unwrap();
    fs::write(dir.join("static/index.html"), "local").unwrap();
    let path = dir.join("config/config.yaml");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, text.replace("host: 127.0.0.1", "host: 127.0.0.127")).unwrap();
    drop(sockets);
    let m = instance(&root);
    m.scan(std::slice::from_ref(&dir)).unwrap();
    select(&m, &bin);
    let failure = m.control(Start, Some(&bin)).unwrap_err();
    let initialized = dir.join("storage/raft_state.json").is_file();
    eprintln!("first failure {} initialized {initialized}", failure.code);
    assert!(initialized);
    assert!(!root.join("qdrant/qdrant.pid").exists());
    m.save(&text, &m.read().unwrap().revision).unwrap();
    drop(m);
    let m = instance(&root);
    m.scan(&[dir]).unwrap();
    let ok = m.control(Start, Some(&bin)).unwrap();
    eprintln!("restored Qdrant {:?} ports {http}/{grpc}", ok.pid);
    insert(http, 18);
    query(http, 18);
    m.shutdown().unwrap();
}
