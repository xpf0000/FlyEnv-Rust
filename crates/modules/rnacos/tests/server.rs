//! Isolated module operations. The opt-in tests require local 0.8.6 and 0.7.10 binaries.
#![cfg(target_os = "macos")]
use flyenv_module_api::{
    module::{ConfigProvider, InstallationProvider, LogProvider, ServiceProvider, SoftwareModule},
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{Phase, ServiceAction::*},
};
use flyenv_rnacos::RnacosModule;
use std::{
    env, fs,
    net::TcpListener,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};
fn instance(root: &Path) -> RnacosModule {
    RnacosModule::new(
        root,
        Arc::new(flyenv_platform::version_cache::VersionCache::new(
            root.into(),
        )),
        Arc::default(),
    )
    .unwrap()
}
fn select(m: &RnacosModule, path: &Path) {
    m.save_preferences(VersionPreferences {
        selected: path.display().to_string(),
        ..Default::default()
    })
    .unwrap();
}
fn bin(dir: &Path, version: &str) -> PathBuf {
    fs::create_dir_all(dir).unwrap();
    let path = dir.join("rnacos");
    fs::write(
        &path,
        format!(
            r#"#!/bin/sh
if [ "$1" = --version ]; then
echo p >> "$0.calls"
echo 'rNaCos  V{version}'
exit
fi
echo "$RNACOS_INIT_ADMIN_PASSWORD current-failure" >&2
exit 42
"#
        ),
    )
    .unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    path
}
fn console(m: &RnacosModule, path: &Path) -> flyenv_shared::Result<String> {
    let call = m
        .operations()
        .into_iter()
        .find(|o| o.name == "consoleUrl")
        .unwrap();
    let result = call.invoke(&serde_json::json!({"bin":path}).to_string())?;
    Ok(serde_json::from_str(&result).unwrap())
}
#[test]
fn discovery_cache_keeps_distinct_paths_and_reprobes_failures() {
    if let Some(root) = env::var_os("FLYENV_RNACOS_CACHE_FIXTURE") {
        let root = PathBuf::from(root);
        let dirs = ["a", "b", "c"].map(|d| root.join(d));
        let report = instance(&root)
            .scan_report_in_batch(&dirs, &Default::default())
            .unwrap();
        assert!(
            report
                .issues
                .iter()
                .any(|i| i.bin == dirs[2].join("rnacos"))
        );
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let dirs = ["a", "b", "c"].map(|p| root.join(p));
    let bins = [
        bin(&dirs[0], "0.7.10"),
        bin(&dirs[1], "0.7.10"),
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
            .env("FLYENV_RNACOS_CACHE_FIXTURE", &root)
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
    bin(&dirs[0], "0.8.6.3");
    let rows = instance(&root).scan(&dirs).unwrap();
    assert_eq!(
        rows.iter().find(|r| bins.contains(&r.bin)).unwrap().version,
        "0.8.6.3"
    );
}
#[test]
fn env_documents_and_version_logs() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let m = instance(&root);
    let base = root.join("rnacos");
    let first = m.read_target("zh").unwrap();
    assert!(
        first.text.contains("环境变量")
            && first
                .text
                .contains(&base.join("data").display().to_string())
    );
    assert_eq!(m.read_target("en").unwrap(), first);
    assert!(
        m.default_for_target("zh")
            .unwrap()
            .unwrap()
            .contains("# RNACOS_DATA_DIR=\n")
    );
    assert!(
        m.default_text()
            .unwrap()
            .unwrap()
            .contains("Environment Variables")
    );
    let next = m.save("# new", &first.revision).unwrap();
    assert!(m.save("old", &first.revision).is_err());
    fs::write(&next.path, "external").unwrap();
    assert!(m.save("overwrite", &next.revision).is_err());
    assert!(m.read_log("out", None).is_err());
    let a = bin(&root.join("old"), "0.7.10");
    let b = bin(&root.join("new"), "0.8.6");
    m.scan(&[root.join("old"), root.join("new")]).unwrap();
    select(&m, &a);
    assert_eq!(console(&m, &a).unwrap(), "http://127.0.0.1:10848/rnacos/");
    fs::write(
        base.join("rnacos.conf"),
        " RNACOS_HTTP_CONSOLE_PORT = '23111'",
    )
    .unwrap();
    assert_eq!(console(&m, &a).unwrap(), "http://127.0.0.1:23111/rnacos/");
    let p = base.join("rnacos-0.7.10-start-out.log");
    fs::write(&p, "alpha").unwrap();
    let first = m.read_log("out", None).unwrap();
    assert_eq!(first.text, "alpha");
    fs::rename(&p, base.join("prev")).unwrap();
    fs::write(&p, "beta").unwrap();
    let second = m.read_log("out", first.cursor.as_ref()).unwrap();
    assert_eq!(second.text, "beta");
    assert!(m.clear_confirmed("out", &first.cursor.unwrap().id).is_err());
    m.clear_confirmed("out", &second.cursor.unwrap().id)
        .unwrap();
    assert_eq!(fs::read_to_string(&p).unwrap(), "");
    select(&m, &b);
    let q = base.join("rnacos-0.8.6-start-error.log");
    symlink(base.join("prev"), &q).unwrap();
    assert!(m.clear("error").is_err());
    assert_eq!(fs::read_to_string(base.join("prev")).unwrap(), "alpha");
    assert!(console(&m, &a).is_err());
}
fn request(port: u16, put: bool) -> String {
    let mut command = Command::new("/usr/bin/curl");
    command.args(["-q", "--noproxy", "*", "-fsS", "--max-time", "3"]);
    if put {
        command.args(["-d", "content=retained"]);
    }
    let res = command
        .arg(format!(
            "http://127.0.0.1:{port}/nacos/v1/cs/configs?dataId=private&group=DEFAULT_GROUP"
        ))
        .output()
        .unwrap();
    assert!(res.status.success(), "{:?}", res.stderr);
    String::from_utf8(res.stdout).unwrap()
}
#[test]
#[ignore = "Requires private macOS R-Nacos 0.8.6 and 0.7.10 executables"]
fn real_local_server_reopens_after_switch_and_handles_stale_requests() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let base = root.join("rnacos");
    let dirs = ["a", "b", "legacy", "failure"].map(|p| root.join(p));
    for d in &dirs {
        fs::create_dir(d).unwrap();
    }
    let [a, b, legacy, _] = dirs.clone().map(|d| d.join("rnacos"));
    for p in [&a, &b] {
        fs::copy(env::var_os("FLYENV_RNACOS_BIN").unwrap(), p).unwrap();
    }
    fs::copy(env::var_os("FLYENV_RNACOS_LEGACY_BIN").unwrap(), &legacy).unwrap();
    let fail = bin(&dirs[3], "0.9.0");
    let m = instance(&root);
    let rows = m.scan(&dirs).unwrap();
    for (path, version) in [(&a, "0.8.6"), (&b, "0.8.6"), (&legacy, "0.7.10")] {
        assert!(rows.iter().any(|r| r.bin == *path && r.version == version));
    }
    select(&m, &a);
    let sockets = [(); 4].map(|_| TcpListener::bind("127.0.0.1:0").unwrap());
    let [http, grpc, console_port, busy] =
        sockets.each_ref().map(|s| s.local_addr().unwrap().port());
    let [s, t, u, blocker] = sockets;
    drop((s, t, u));
    let doc = m.read().unwrap();
    let text = format!(
        "# Env\nRNACOS_HTTP_PORT={busy}\nRNACOS_HTTP_PORT={http}\nRNACOS_GRPC_PORT={grpc}\nRNACOS_HTTP_CONSOLE_PORT={console_port}\nRNACOS_INIT_ADMIN_PASSWORD=private=x\nRNACOS_DATA_DIR={}\n",
        root.join("elsewhere").display()
    );
    let saved = m.save(&text, &doc.revision).unwrap();
    let first = m.control(Start, Some(&a)).unwrap();
    eprintln!("R-Nacos {http}/{grpc}/{console_port} first {:?}", first.pid);
    assert_eq!(
        fs::read_to_string(base.join("rnacos.pid")).unwrap().trim(),
        first.pid.unwrap().to_string()
    );
    assert_eq!(m.control(Start, Some(&a)).unwrap().pid, first.pid);
    assert!(!root.join("elsewhere").exists());
    let url = format!("http://127.0.0.1:{console_port}/rnacos/");
    assert_eq!(console(&m, &a).unwrap(), url);
    fs::write(
        base.join("rnacos.conf"),
        format!("  RNACOS_HTTP_CONSOLE_PORT = '{http}'\nRNACOS_HTTP_CONSOLE_PORT={console_port}\n"),
    )
    .unwrap();
    assert_eq!(
        console(&m, &a).unwrap(),
        format!("http://127.0.0.1:{http}/rnacos/")
    );
    fs::write(
        base.join("rnacos.conf"),
        format!(" RNACOS_HTTP_CONSOLE_PORT = '{busy}'\n"),
    )
    .unwrap();
    assert_eq!(console(&m, &a).unwrap(), url);
    assert!(console(&m, &b).is_err());
    assert_eq!(request(http, true), "true");
    assert_eq!(request(http, false), "retained");
    let pid_file = base.join("rnacos.pid");
    fs::write(&pid_file, "1").unwrap();
    assert!(m.control(Start, Some(&b)).is_err());
    assert_eq!(m.status().unwrap().pid, first.pid);
    fs::write(&pid_file, first.pid.unwrap().to_string()).unwrap();
    let extra = base.join("data/unknown");
    symlink(&doc.path, &extra).unwrap();
    assert!(m.control(Start, Some(&b)).is_err());
    assert_eq!(m.status().unwrap().pid, first.pid);
    fs::remove_file(extra).unwrap();
    let conflict = m
        .save(
            &text.replace(&format!("PORT={grpc}"), &format!("PORT={busy}")),
            &saved.revision,
        )
        .unwrap();
    assert_eq!(m.control(Start, Some(&b)).unwrap_err().code, "listen");
    assert_eq!(m.status().unwrap().pid, first.pid);
    drop(blocker);
    m.save(&text, &conflict.revision).unwrap();
    fs::write(
        base.join("rnacos-0.9.0-start-error.log"),
        "previous-error\n",
    )
    .unwrap();
    let error = m.control(Start, Some(&fail)).unwrap_err();
    assert!(
        error.message.contains("current-failure")
            && !error.message.contains("previous-error")
            && !error.message.contains("private=x"),
        "{}",
        error.message
    );
    let recovered = m.status().unwrap();
    assert_eq!(recovered.bin.as_deref(), Some(a.as_path()));
    assert_eq!(request(http, false), "retained");
    let second = m.control(Start, Some(&b)).unwrap();
    assert_ne!(second.pid, recovered.pid);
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
    assert_eq!(request(http, false), "retained");
    let third = m
        .control(
            RestartSaved {
                generation: second.generation,
            },
            Some(&b),
        )
        .unwrap();
    assert_ne!(third.pid, second.pid);
    eprintln!(
        "recovered {:?} switched {:?} saved {:?}",
        recovered.pid, second.pid, third.pid
    );
    assert_eq!(m.control(Stop, None).unwrap().state, Phase::Stopped);
    assert!(!base.join("rnacos.pid").exists());
    assert!(console(&m, &b).is_err());
    assert!(m.read_log("out", None).unwrap().exists && m.read_log("error", None).unwrap().exists);
    drop(m);
    let m = instance(&root);
    m.scan(&dirs).unwrap();
    for name in ["index", "log_1"] {
        let path = base.join("data").join(name);
        let moved = base.join("moved");
        fs::rename(&path, &moved).unwrap();
        assert!(m.control(Start, Some(&a)).is_err());
        assert!(!path.exists());
        fs::rename(&moved, &path).unwrap();
    }
    let reopened = m.control(StartVersion, Some(&b)).unwrap();
    assert_eq!(request(http, false), "retained");
    eprintln!("reopened {:?}", reopened.pid);
    m.shutdown().unwrap();
    for port in [http, grpc, console_port] {
        assert!(std::net::TcpStream::connect(("127.0.0.1", port)).is_err());
    }
}

#[test]
fn first_service_attempt_can_precede_the_editor() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let m = instance(&root);
    let base = root.join("rnacos");
    let dir = root.join("test install");
    let a = bin(&dir, "0.8.6");
    fs::write(&a,r#"#!/bin/sh
if [ "$1" = --version ]; then echo 'rnacos 0.8.6'; exit; fi
[ "$1" = -e ] && [ -f "$2" ] && [ ! -s "$2" ] && [ "$PWD" = "${0%/*}" ] && echo "$RNACOS_DATA_DIR" >&2
exit 1
"#).unwrap();
    m.scan(&[dir]).unwrap();
    select(&m, &a);
    let err = m.control(Start, Some(&a)).unwrap_err();
    assert!(
        err.message
            .contains(&base.join("data").display().to_string()),
        "{}",
        err.message
    );
    assert!(!base.join("rnacos.env").exists());
    assert!(m.read_target("zh").unwrap().text.contains("环境变量"));
}

#[test]
#[ignore = "Probes 0.7.10 with all inbound networking denied by the macOS sandbox"]
fn legacy_hosts_are_ignored_in_a_no_listener_sandbox() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let bin = root.join("rnacos");
    fs::copy(env::var_os("FLYENV_RNACOS_LEGACY_BIN").unwrap(), &bin).unwrap();
    let env_file = root.join("rnacos.env");
    fs::write(&env_file, "").unwrap();
    let sockets = [(); 3].map(|_| TcpListener::bind("127.0.0.1:0").unwrap());
    let [http, grpc, console] = sockets
        .each_ref()
        .map(|s| s.local_addr().unwrap().port().to_string());
    drop(sockets);
    let mut cmd = Command::new("/usr/bin/sandbox-exec");
    cmd.env_clear().current_dir(&root).env("HOME",&root).env("TMPDIR",&root)
 .env("RNACOS_HTTP_PORT",&http).env("RNACOS_GRPC_PORT",&grpc).env("RNACOS_HTTP_CONSOLE_PORT",&console)
 .env("RNACOS_SDK_HOST","127.0.0.1").env("RNACOS_CONSOLE_HOST","127.0.0.1")
 .env("RNACOS_DATA_DIR",root.join("data"))
 .args(["-p",r#"(version 1)(allow default)(deny network*)(allow network-bind (local ip "localhost:*"))"#])
 .arg(&bin).arg("-e").arg(&env_file);
    let out = flyenv_platform::command::command_output(&mut cmd, std::time::Duration::from_secs(8))
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!out.status.success() && text.contains("PermissionDenied"));
    for p in [http, grpc, console] {
        assert!(text.contains(&format!("0.0.0.0:{p}")));
    }
}

#[test]
#[ignore = "Requires the official macOS R-Nacos 0.8.9 executable"]
fn first_listener_failure_can_reopen_only_the_same_initialized_store() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let dir = root.join("install");
    fs::create_dir(&dir).unwrap();
    let bin = dir.join("rnacos");
    fs::copy(env::var_os("FLYENV_RNACOS_RETRY_BIN").unwrap(), &bin).unwrap();
    let m = instance(&root);
    m.scan(std::slice::from_ref(&dir)).unwrap();
    select(&m, &bin);
    let sockets = [(); 3].map(|_| TcpListener::bind("127.0.0.1:0").unwrap());
    let [http, grpc, console] = sockets.each_ref().map(|s| s.local_addr().unwrap().port());
    drop(sockets);
    let good = format!(
        "RNACOS_HTTP_PORT={http}\nRNACOS_GRPC_PORT={grpc}\nRNACOS_HTTP_CONSOLE_PORT={console}\nRNACOS_SDK_HOST=127.0.0.1\nRNACOS_CONSOLE_HOST=127.0.0.1\n"
    );
    let bad = good.replace("CONSOLE_HOST=127.0.0.1", "CONSOLE_HOST=127.0.0.127");
    let first = m.save(&bad, &m.read().unwrap().revision).unwrap();
    let failure = m.control(Start, Some(&bin)).unwrap_err();
    let data = root.join("rnacos/data");
    let log = data.join("log_1");
    assert!(
        log.is_file() && data.join("index").is_file(),
        "{}",
        failure.message
    );
    assert!(!root.join("rnacos/rnacos.pid").exists());
    eprintln!(
        "partial first launch {http}/{grpc}/{console} {}",
        failure.message
    );
    m.save(&good, &first.revision).unwrap();
    drop(m);
    let m = instance(&root);
    m.scan(&[dir]).unwrap();
    let started = m.control(Start, Some(&bin)).unwrap();
    assert_eq!(request(http, true), "true");
    assert_eq!(request(http, false), "retained");
    m.control(Stop, None).unwrap();
    let moved = data.join("log_2");
    fs::rename(&log, &moved).unwrap();
    assert_eq!(m.control(Start, Some(&bin)).unwrap_err().code, "ownership");
    assert!(!log.exists());
    fs::copy(&moved, &log).unwrap();
    assert_eq!(m.control(Start, Some(&bin)).unwrap_err().code, "ownership");
    fs::rename(&moved, &log).unwrap();
    let bytes = fs::read(&log).unwrap();
    fs::write(&log, &bytes[..10]).unwrap();
    assert_eq!(m.control(Start, Some(&bin)).unwrap_err().code, "ownership");
    fs::write(&log, bytes).unwrap();
    let reopened = m.control(Start, Some(&bin)).unwrap();
    assert_eq!(request(http, false), "retained");
    eprintln!("retry {:?}, restored {:?}", started.pid, reopened.pid);
    m.shutdown().unwrap();
}
