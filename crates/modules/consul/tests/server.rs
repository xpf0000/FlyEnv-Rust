//! Public module routes with private copies of already installed Consul.
#![cfg(target_os = "macos")]
use flyenv_consul::ConsulModule;
use flyenv_module_api::{
    module::{
        CheckProvider, ConfigProvider, InstallationProvider, LogProvider, ServiceProvider,
        SoftwareModule,
    },
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{Phase, ServiceAction},
};
use serde_json::{Value, json};
use std::{
    env, fs,
    net::{TcpListener, UdpSocket},
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};

fn instance(root: &Path) -> ConsulModule {
    ConsulModule::new(
        root,
        Arc::new(flyenv_platform::version_cache::VersionCache::new(
            root.into(),
        )),
        Arc::default(),
    )
    .unwrap()
}
fn select(module: &ConsulModule, bin: &Path) {
    module
        .save_preferences(VersionPreferences {
            selected: bin.display().to_string(),
            ..Default::default()
        })
        .unwrap();
}
fn specific(module: &ConsulModule, op: &str, args: Value) -> flyenv_shared::Result<Value> {
    let body = module
        .operations()
        .into_iter()
        .find(|o| o.name == op)
        .unwrap()
        .invoke(&args.to_string())?;
    Ok(serde_json::from_str(&body).unwrap())
}
fn fixture(root: &Path, v: &str) -> PathBuf {
    let dir = root.join(v);
    fs::create_dir_all(&dir).unwrap();
    let bin = dir.join("consul");
    fs::write(
        &bin,
        format!("#!/bin/sh\n[ \"$1\" = version ] || exit 5\necho 'Consul v{v}'\n"),
    )
    .unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    bin
}
#[test]
fn select_major_reject_stale_revision_and_preserve_missing_default() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let m = instance(&root);
    let bins = ["1.22.7", "2.0.3", "2.1.1"].map(|v| fixture(&root, v));
    let rows = m
        .scan(
            &bins
                .iter()
                .map(|p| p.parent().unwrap().into())
                .collect::<Vec<_>>(),
        )
        .unwrap();
    assert_eq!(
        rows.iter()
            .filter(|r| bins.contains(&r.bin))
            .map(|r| r.version.as_str())
            .collect::<Vec<_>>(),
        ["2.1.1", "2.0.3", "1.22.7"]
    );
    select(&m, &bins[0]);
    let a = m.read_target("1").unwrap();
    assert!(a.path.ends_with("consul-1.json"));
    assert_eq!(Some(a.text.clone()), m.default_text().unwrap());
    assert_eq!(
        serde_json::from_str::<Value>(&a.text).unwrap(),
        json!({"server":true,"bootstrap_expect":1,"client_addr":"127.0.0.1","ui_config":{"enabled":true}})
    );
    select(&m, &bins[1]);
    assert!(m.read_target("1").is_err());
    let b = m.read().unwrap();
    assert_ne!(a.revision, b.revision);
    assert!(m.save(&a.text, &a.revision).is_err());
    fs::remove_file(b.path.with_extension("default")).unwrap();
    select(&m, &bins[2]);
    assert_eq!(b, m.read_target("2").unwrap());
    assert_eq!(None, m.default_text().unwrap());
    fs::write(&b.path, "{}").unwrap();
    assert!(m.save(&b.text, &b.revision).is_err());
    for (port, expected) in [
        (json!("9123"), 9123),
        (json!(65536), 8500),
        (json!(1), 1),
        (json!(0), 8500),
        (json!(30.5), 8500),
    ] {
        fs::write(&b.path, json!({"ports":{"http":port}}).to_string()).unwrap();
        assert_eq!(
            specific(&m, "consoleUrl", json!({"bin":bins[2]})).unwrap(),
            format!("http://127.0.0.1:{expected}/ui/")
        );
    }
    fs::write(&b.path, "{").unwrap();
    assert_eq!(
        specific(&m, "consoleUrl", json!({"bin":bins[2]})).unwrap(),
        "http://127.0.0.1:8500/ui/"
    );
    assert!(m.check(&bins[2]).is_err());
    let volumes = root.join("volumes");
    fs::create_dir_all(volumes.join("second")).unwrap();
    symlink(&root, volumes.join("bad")).unwrap();
    for path in ["bad/here", "../outside", "/tmp"] {
        assert!(m.set_storage(&bins[1], &volumes.join(path)).is_err());
    }
    m.set_storage(&bins[1], &volumes.join("second")).unwrap();
    let ret = specific(&m, "storage", json!({"bin":bins[1]})).unwrap();
    assert_eq!(ret["path"], json!(volumes.join("second")));
    assert_eq!(
        m.service_data_directory(&bins[2]).unwrap(),
        root.join("consul/consul-2-data")
    );
    assert_eq!(
        m.service_data_directory(&bins[1]).unwrap(),
        volumes.join("second")
    );
    assert!(m.set_storage(&bins[0], &volumes.join("second")).is_err());
    fs::rename(volumes.join("second"), volumes.join("renamed")).unwrap();
    fs::create_dir(volumes.join("second")).unwrap();
    assert!(m.service_data_directory(&bins[1]).is_err());
    assert!(m.set_storage(&bins[1], &volumes.join("second")).is_err());
}
#[test]
fn incomplete_first_registration_does_not_permit_a_partial_raft_store() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let m = instance(&root);
    let bin = fixture(&root, "2.0.3");
    m.scan(&[bin.parent().unwrap().to_path_buf()]).unwrap();
    let data = root.join("data");
    fs::create_dir(&data).unwrap();
    m.set_storage(&bin, &data).unwrap();
    // The first process wrote its identity but launch ended before readiness.
    fs::write(data.join(".flyenv-release"), "consul-2\n").unwrap();
    fs::write(data.join("node-id"), "11111111-1111-1111-1111-111111111111").unwrap();
    fs::create_dir_all(data.join("raft/snapshots")).unwrap();
    assert!(m.check(&bin).is_err());
}

#[test]
fn shared_log_follows_only_the_live_file_and_never_truncates_a_rotation() {
    let tmp = tempfile::tempdir().unwrap();
    let m = instance(tmp.path());
    let path = tmp.path().join("consul/consul.log");
    let archive = tmp.path().join("consul/consul-1788890000123456789.log");
    assert!(!m.read_log("consul", None).unwrap().exists);
    fs::write(&path, "first\n").unwrap();
    let first = m.read_log("consul", None).unwrap();
    fs::rename(&path, &archive).unwrap();
    fs::write(&path, "replacement\n").unwrap();
    let next = m.read_log("consul", first.cursor.as_ref()).unwrap();
    assert_eq!(next.text, "replacement\n");
    assert!(next.reset);
    assert!(
        m.clear_confirmed("consul", &first.cursor.unwrap().id)
            .is_err()
    );
    assert_eq!(fs::read_to_string(&archive).unwrap(), "first\n");
    assert_eq!(fs::read_to_string(&path).unwrap(), "replacement\n");
}

fn http(port: u16, request: &str) -> String {
    let result = Command::new("/usr/bin/curl")
        .args([
            "-q",
            "--noproxy",
            "*",
            "-sf",
            "--max-time",
            "4",
            "-X",
            request,
            &format!("http://127.0.0.1:{port}/v1/kv/private/item?raw"),
        ])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    String::from_utf8(result.stdout).unwrap()
}

#[test]
#[ignore = "requires a preinstalled macOS binary via FLYENV_CONSUL_BIN"]
fn private_server_preserves_data_across_reopen() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let dir = root.join("program");
    fs::create_dir(&dir).unwrap();
    let bin = dir.join("consul");
    fs::copy(env::var_os("FLYENV_CONSUL_BIN").unwrap(), &bin).unwrap();
    let listeners: Vec<_> = (0..5)
        .map(|_| TcpListener::bind("127.0.0.1:0").unwrap())
        .collect();
    let ports: Vec<_> = listeners
        .iter()
        .map(|l| l.local_addr().unwrap().port())
        .collect();
    drop(listeners);
    let candidate = fixture(&root, "9.0.0");
    fs::write(&candidate,"#!/bin/sh\nif [ \"$1\" = version ]; then echo 'Consul v9.0.0'; exit; fi\necho rejected-candidate >&2\nexit 27\n").unwrap();
    let other = root.join("another member");
    fs::create_dir(&other).unwrap();
    for reopen in [false, true] {
        let m = instance(&root);
        let rows = m
            .scan(&[dir.clone(), candidate.parent().unwrap().to_path_buf()])
            .unwrap();
        let v = &rows.iter().find(|r| r.bin == bin).unwrap().version;
        select(&m, &bin);
        let doc = m.read().unwrap();
        if !reopen {
            let mut config: Value = serde_json::from_str(&doc.text).unwrap();
            config["ports"] = json!({"http":ports[0],"server":ports[1],"serf_lan":ports[2],"serf_wan":ports[3],"dns":ports[4],"https":-1,"grpc":-1,"grpc_tls":-1});
            config["disable_update_check"] = json!(true);
            m.save(&config.to_string(), &doc.revision).unwrap();
        }
        let original = m.service_data_directory(&bin).unwrap();
        m.check(&bin).unwrap();
        let status = m.control(ServiceAction::Start, Some(&bin)).unwrap();
        assert_eq!(status.state, Phase::Running);
        let pid = status.pid.unwrap();
        assert_eq!(
            fs::read_to_string(root.join("consul/consul.pid"))
                .unwrap()
                .trim(),
            pid.to_string()
        );
        eprintln!("Consul {v} PID {pid} endpoints {ports:?}");
        assert_eq!(
            m.control(ServiceAction::Start, Some(&bin)).unwrap().pid,
            Some(pid)
        );
        let ui = Command::new("/usr/bin/curl")
            .args([
                "-q",
                "--noproxy",
                "*",
                "-sf",
                "--max-time",
                "4",
                &format!("http://127.0.0.1:{}/ui/", ports[0]),
            ])
            .output()
            .unwrap();
        assert!(String::from_utf8_lossy(&ui.stdout).contains("<title>Consul"));
        let dns = Command::new("/usr/bin/dig")
            .args([
                "@127.0.0.1",
                "-p",
                &ports[4].to_string(),
                "consul.service.consul",
                "A",
                "+short",
                "+time=2",
                "+tries=1",
            ])
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&dns.stdout).trim(), "127.0.0.1");
        if !reopen {
            let put = Command::new("/usr/bin/curl")
                .args([
                    "-q",
                    "--noproxy",
                    "*",
                    "-sf",
                    "--max-time",
                    "4",
                    "-X",
                    "PUT",
                    "--data",
                    "retained",
                    &format!("http://127.0.0.1:{}/v1/kv/private/item", ports[0]),
                ])
                .output()
                .unwrap();
            assert_eq!(put.stdout, b"true");
            let busy = TcpListener::bind("127.0.0.1:0").unwrap();
            let current = m.read().unwrap();
            let mut config: Value = serde_json::from_str(&current.text).unwrap();
            config["ports"]["http"] = json!(busy.local_addr().unwrap().port());
            let changed = m.save(&config.to_string(), &current.revision).unwrap();
            assert!(m.control(ServiceAction::Restart, Some(&bin)).is_err());
            assert_eq!(m.status().unwrap().pid, Some(pid));
            m.save(&current.text, &changed.revision).unwrap();
            m.set_storage(&bin, &other).unwrap();
            assert!(fs::read_dir(&other).unwrap().next().is_none());
            assert_eq!(m.status().unwrap().pid, Some(pid));
            m.set_storage(&bin, &original).unwrap();
        }
        assert_eq!(http(ports[0], "GET"), "retained");
        if reopen {
            let current = m.read().unwrap();
            select(&m, &candidate);
            m.save(&current.text, &m.read().unwrap().revision).unwrap();
            select(&m, &bin);
            let error = m
                .control(ServiceAction::Start, Some(&candidate))
                .unwrap_err();
            assert!(error.message.contains("rejected-candidate"), "{error}");
            let restored = m.status().unwrap();
            assert_eq!(restored.bin.as_deref(), Some(bin.as_path()));
            assert_ne!(restored.pid, Some(pid));
            eprintln!(
                "Recovered prior PID {:?} after candidate rejected",
                restored.pid
            );
            assert_eq!(http(ports[0], "GET"), "retained");
            m.set_storage(&bin, &other).unwrap();
            let changed = m.control(ServiceAction::Restart, Some(&bin)).unwrap();
            assert_ne!(changed.pid, restored.pid);
            assert!(other.join("node-id").is_file());
            assert_ne!(
                fs::read(other.join("node-id")).unwrap(),
                fs::read(original.join("node-id")).unwrap()
            );
            assert_eq!(m.service_data_directory(&bin).unwrap(), other);
            m.set_storage(&bin, &original).unwrap();
            let back = m
                .control(
                    ServiceAction::RestartSaved {
                        generation: changed.generation,
                    },
                    Some(&bin),
                )
                .unwrap();
            assert_ne!(back.pid, changed.pid);
            assert_eq!(http(ports[0], "GET"), "retained");
            eprintln!("Picked and original PIDs {:?} {:?}", changed.pid, back.pid);
        }
        let logs = m.read_log("consul", None).unwrap();
        eprintln!("Log {:?} bytes {}", logs.path, logs.text.len());
        assert!(!logs.text.is_empty());
        let state = m.control(ServiceAction::Stop, Some(&bin)).unwrap();
        assert_eq!(state.state, Phase::Stopped);
        assert!(!root.join("consul/consul.pid").exists());
        for p in &ports {
            assert!(std::net::TcpStream::connect(("127.0.0.1", *p)).is_err());
        }
        for p in &ports[2..] {
            UdpSocket::bind(("127.0.0.1", *p)).unwrap();
        }
        m.clear_confirmed("consul", &logs.cursor.unwrap().id)
            .unwrap();
        assert_eq!(fs::metadata(&logs.path).unwrap().len(), 0);
        let raft = original.join("raft");
        let moved = root.join("moved");
        fs::rename(&raft, &moved).unwrap();
        assert!(m.check(&bin).is_err());
        assert!(!raft.exists());
        fs::rename(&moved, &raft).unwrap();
        m.shutdown().unwrap();
    }
}

#[test]
#[ignore = "requires an installed macOS Consul with its default WAL store"]
fn missing_raft_storage_never_bootstraps_an_empty_replacement() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let dir = root.join("program");
    fs::create_dir(&dir).unwrap();
    let bin = dir.join("consul");
    fs::copy(env::var_os("FLYENV_CONSUL_BIN").unwrap(), &bin).unwrap();
    let listeners: Vec<_> = (0..5)
        .map(|_| TcpListener::bind("127.0.0.1:0").unwrap())
        .collect();
    let ports: Vec<_> = listeners
        .iter()
        .map(|l| l.local_addr().unwrap().port())
        .collect();
    let open = || {
        let m = instance(&root);
        m.scan(std::slice::from_ref(&dir)).unwrap();
        select(&m, &bin);
        m
    };
    let m = open();
    let doc = m.read().unwrap();
    let mut config: Value = serde_json::from_str(&doc.text).unwrap();
    config["ports"] = json!({"http":ports[0],"server":ports[1],"serf_lan":ports[2],"serf_wan":ports[3],"dns":ports[4],"https":-1,"grpc":-1,"grpc_tls":-1});
    config["disable_update_check"] = json!(true);
    m.save(&config.to_string(), &doc.revision).unwrap();
    let original = m.service_data_directory(&bin).unwrap();
    let raft = original.join("raft");
    let wal = raft.join("wal");
    let meta = wal.join("wal-meta.db");
    drop(listeners);
    let first = m.control(ServiceAction::Start, Some(&bin)).unwrap();
    let url = format!("http://127.0.0.1:{}/v1/kv/private/item", ports[0]);
    let put = Command::new("/usr/bin/curl")
        .args([
            "-q",
            "--noproxy",
            "*",
            "-sf",
            "--max-time",
            "4",
            "-X",
            "PUT",
            "--data",
            "retained",
            &url,
        ])
        .output()
        .unwrap();
    assert_eq!(put.stdout, b"true");
    assert_eq!(http(ports[0], "GET"), "retained");
    m.control(ServiceAction::Stop, Some(&bin)).unwrap();
    m.shutdown().unwrap();
    drop(m);
    let m = open();
    let hold = root.join("held");
    fs::rename(&raft, &hold).unwrap();
    fs::create_dir_all(raft.join("snapshots")).unwrap();
    if let Ok(state) = m.control(ServiceAction::Start, Some(&bin)) {
        let code = Command::new("/usr/bin/curl")
            .args([
                "-q",
                "--noproxy",
                "*",
                "-s",
                "--max-time",
                "4",
                "-o",
                "/dev/null",
                "-w",
                "%{http_code}",
                &url,
            ])
            .output()
            .unwrap();
        m.control(ServiceAction::Stop, Some(&bin)).unwrap();
        panic!(
            "PID {:?} replaced {:?} with a fresh Raft store. KV HTTP {}",
            state.pid,
            first.pid,
            String::from_utf8_lossy(&code.stdout)
        );
    }
    assert!(!wal.exists());
    fs::remove_dir(raft.join("snapshots")).unwrap();
    fs::copy(hold.join("peers.info"), raft.join("peers.info")).unwrap();
    assert!(m.check(&bin).is_err());
    fs::remove_file(raft.join("peers.info")).unwrap();
    fs::remove_dir(&raft).unwrap();
    fs::rename(&hold, &raft).unwrap();
    let segment = fs::read_dir(&wal)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|v| v == "wal"))
        .unwrap();
    for entry in [&meta, &segment] {
        fs::rename(entry, &hold).unwrap();
        assert!(m.check(&bin).is_err());
        let replacement = fs::File::create(entry).unwrap();
        assert!(m.check(&bin).is_err());
        replacement.set_len(hold.metadata().unwrap().len()).unwrap();
        drop(replacement);
        assert!(m.check(&bin).is_err());
        if entry == &meta {
            fs::copy(&hold, entry).unwrap();
            assert!(
                m.check(&bin).is_err(),
                "a different metadata inode was admitted"
            );
        }
        fs::remove_file(entry).unwrap();
        symlink(&hold, entry).unwrap();
        assert!(m.check(&bin).is_err());
        fs::remove_file(entry).unwrap();
        fs::rename(&hold, entry).unwrap();
    }
    // Simulate a database registered before the additional file identities.
    let registry = root.join("consul/storage.json");
    let mut old: Value = serde_json::from_slice(&fs::read(&registry).unwrap()).unwrap();
    let key = original.to_str().unwrap();
    assert!(
        old["records"][key]
            .as_object_mut()
            .unwrap()
            .remove("wal")
            .is_some()
    );
    fs::write(&registry, old.to_string()).unwrap();
    m.check(&bin).unwrap();
    let other = root.join("other");
    fs::create_dir(&other).unwrap();
    m.set_storage(&bin, &other).unwrap();
    let prior = m.control(ServiceAction::Start, Some(&bin)).unwrap();
    m.set_storage(&bin, &original).unwrap();
    fs::rename(&wal, &hold).unwrap();
    assert!(m.control(ServiceAction::Restart, Some(&bin)).is_err());
    assert_eq!(m.status().unwrap().pid, prior.pid);
    assert!(!wal.exists());
    fs::rename(&hold, &wal).unwrap();
    let restored = m.control(ServiceAction::Restart, Some(&bin)).unwrap();
    assert_eq!(http(ports[0], "GET"), "retained");
    let migrated: Value = serde_json::from_slice(&fs::read(&registry).unwrap()).unwrap();
    assert!(migrated["records"][key]["wal"].is_object());
    eprintln!(
        "HTTP {}, first {:?}, preserved {:?}, recovered {:?}",
        ports[0], first.pid, prior.pid, restored.pid
    );
    m.control(ServiceAction::Stop, Some(&bin)).unwrap();
    m.shutdown().unwrap();
}

// Keep the saved preference on A but explicitly start a real B through the named route.
fn named_agent(test: impl FnOnce(&ConsulModule, &Path, &Path, &Path, u16)) {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let dir = root.join("running");
    fs::create_dir(&dir).unwrap();
    let b = dir.join("consul");
    fs::copy(env::var_os("FLYENV_CONSUL_BIN").unwrap(), &b).unwrap();
    let a = fixture(&root, "2.0.0");
    let m = instance(&root);
    m.scan(&[dir, a.parent().unwrap().into()]).unwrap();
    select(&m, &a);
    let listeners: Vec<_> = (0..5)
        .map(|_| TcpListener::bind("127.0.0.1:0").unwrap())
        .collect();
    let ports: Vec<_> = listeners
        .iter()
        .map(|l| l.local_addr().unwrap().port())
        .collect();
    let doc = m.read().unwrap();
    let mut config: Value = serde_json::from_str(&doc.text).unwrap();
    config["ports"] = json!({"http":ports[0],"server":ports[1],"serf_lan":ports[2],"serf_wan":ports[3],"dns":ports[4],"https":-1,"grpc":-1,"grpc_tls":-1});
    config["disable_update_check"] = json!(true);
    m.save(&config.to_string(), &doc.revision).unwrap();
    drop(listeners);
    let state = m.control(ServiceAction::StartVersion, Some(&b)).unwrap();
    assert_eq!(state.bin.as_deref(), Some(b.as_path()));
    let url = format!("http://127.0.0.1:{}/v1/kv/private/item", ports[0]);
    let put = Command::new("/usr/bin/curl")
        .args([
            "-q",
            "--noproxy",
            "*",
            "-sf",
            "--max-time",
            "4",
            "-X",
            "PUT",
            "--data",
            "retained",
            &url,
        ])
        .output()
        .unwrap();
    assert_eq!(put.stdout, b"true");
    eprintln!("Named B {:?}, HTTP {}", state.pid, ports[0]);
    test(&m, &root, &a, &b, ports[0]);
    m.shutdown().unwrap();
}

// Hold only the child launched by this test, after matching both PID records.
fn paused(root: &Path, m: &ConsulModule) -> impl Drop + use<> {
    let pid = m.status().unwrap().pid.unwrap();
    assert!(pid > 1);
    let base = root.join("consul");
    let owns = |path: PathBuf| fs::read_to_string(path).is_ok_and(|s| s.trim() == pid.to_string());
    assert!(owns(base.join("consul.pid")));
    assert!(
        fs::read_dir(base.join("runtime"))
            .unwrap()
            .any(|d| owns(d.unwrap().path().join("launched.pid")))
    );
    struct Resume(u32, PathBuf);
    impl Drop for Resume {
        fn drop(&mut self) {
            assert!(
                Command::new("/bin/kill")
                    .args(["-CONT", &self.0.to_string()])
                    .status()
                    .unwrap()
                    .success()
            );
            // On macOS a stopped Go process can miss the pending interrupt.
            // Only release this test's pause, never signal the replacement.
            std::thread::sleep(std::time::Duration::from_millis(350));
            let matches =
                |p: PathBuf| fs::read_to_string(p).is_ok_and(|s| s.trim() == self.0.to_string());
            if matches(self.1.join("consul.pid"))
                && fs::read_dir(self.1.join("runtime"))
                    .unwrap()
                    .any(|d| matches(d.unwrap().path().join("launched.pid")))
            {
                let result = Command::new("/bin/kill")
                    .args(["-INT", &self.0.to_string()])
                    .status()
                    .unwrap();
                assert!(result.success() || !matches(self.1.join("consul.pid")));
            }
        }
    }
    assert!(
        Command::new("/bin/kill")
            .args(["-STOP", &pid.to_string()])
            .status()
            .unwrap()
            .success()
    );
    Resume(pid, base)
}
fn wait_for(condition: impl Fn() -> bool) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(6);
    while !condition() {
        assert!(std::time::Instant::now() < until);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

#[test]
#[ignore = "requires private FLYENV_CONSUL_BIN for a real named service"]
fn named_consul_keeps_the_running_target_and_restart_generation() {
    named_agent(|m, root, a, b, port| {
        let original = m.status().unwrap();
        let first = m.control(ServiceAction::Restart, Some(b)).unwrap();
        assert_ne!(first.pid, original.pid);
        assert_eq!(first.bin.as_deref(), Some(b));
        let saved = |generation| ServiceAction::RestartSaved { generation };
        assert_eq!(
            m.control(saved(original.generation), Some(b))
                .unwrap_err()
                .code,
            "superseded"
        );
        assert_eq!(
            m.control(saved(first.generation), Some(a))
                .unwrap_err()
                .code,
            "superseded"
        );
        assert_eq!(m.status().unwrap().pid, first.pid);
        let second = m.control(saved(first.generation), Some(b)).unwrap();
        assert_ne!(second.pid, first.pid);
        assert_eq!(second.bin.as_deref(), Some(b));
        assert_eq!(
            m.control(ServiceAction::Restart, Some(a)).unwrap_err().code,
            "inUse"
        );
        assert_eq!(m.status().unwrap().pid, second.pid);
        assert_eq!(Path::new(&m.get_preferences().unwrap().selected), a);
        assert_eq!(http(port, "GET"), "retained");
        eprintln!("Named B restarted {:?}, saved {:?}", first.pid, second.pid);
        let generation = m.status().unwrap().generation;
        std::thread::scope(|s| {
            let resume = paused(root, m);
            let restart = s.spawn(|| m.control(saved(generation), Some(b)));
            wait_for(|| m.status().unwrap().state == Phase::Stopping);
            let stop = s.spawn(|| m.control(ServiceAction::Stop, None));
            wait_for(|| m.status().unwrap().generation != generation);
            drop(resume);
            assert_eq!(restart.join().unwrap().unwrap_err().code, "superseded");
            assert_eq!(stop.join().unwrap().unwrap().state, Phase::Stopped);
            assert!(m.status().unwrap().pid.is_none());
        });
    });
}
#[test]
#[ignore = "requires private FLYENV_CONSUL_BIN for a real switch"]
fn named_consul_recovers_when_candidate_changes_during_stop() {
    named_agent(|m, root, a, b, port| {
        for cause in ["selection", "ownership", "closing"] {
            let pid = m.status().unwrap().pid.unwrap();
            let cancellation = flyenv_platform::command::Cancellation::default();
            std::thread::scope(|s| {
                let resume = paused(root, m);
                let switching =
                    s.spawn(|| cancellation.run(|| m.control(ServiceAction::Start, Some(a))));
                wait_for(|| m.status().unwrap().state == Phase::Stopping);
                match cause {
                    "selection" => {
                        let replacement = root.join("updated");
                        fs::write(&replacement,"#!/bin/sh\nif [ \"$1\" = version ]; then echo 'Consul v2.0.1'; exit; fi\n/usr/bin/touch launched-replacement\nexit 5\n").unwrap();
                        fs::set_permissions(&replacement, fs::Permissions::from_mode(0o700))
                            .unwrap();
                        fs::rename(&replacement, a).unwrap();
                        let scan = m
                            .scan(&[a.parent().unwrap().into(), b.parent().unwrap().into()])
                            .unwrap();
                        assert!(scan.iter().any(|r| r.bin == a && r.version == "2.0.1"));
                    }
                    "ownership" => {
                        let candidate = fs::read_dir(root.join("consul/runtime"))
                            .unwrap()
                            .map(|d| d.unwrap().path())
                            .find(|p| !p.join("launched.pid").exists())
                            .unwrap();
                        fs::write(candidate.join("consul.json"), "{}").unwrap();
                    }
                    _ => cancellation.cancel(),
                }
                drop(resume);
                let err = switching.join().unwrap().unwrap_err();
                let after = m.status().unwrap();
                eprintln!(
                    "Candidate {cause} returned {}. Previous PID {pid}, now {:?}",
                    err.code, after.pid
                );
                assert_eq!(err.code, cause);
                assert!(!a.parent().unwrap().join("launched-replacement").exists());
                if cause == "closing" {
                    assert!(after.pid.is_none());
                } else {
                    assert_ne!(after.pid, Some(pid));
                    assert_eq!(after.bin.as_deref(), Some(b));
                    assert_eq!(after.state, Phase::Running);
                    assert_eq!(http(port, "GET"), "retained");
                }
            });
        }
    });
}

#[test]
fn rejected_candidate_keeps_diagnostic_on_cleanup_failure() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let m = instance(&root);
    let bin = fixture(&root, "2.0.3");
    let data = root.join("empty");
    fs::create_dir(&data).unwrap();
    fs::write(
        &bin,
        r#"#!/bin/sh
if [ "$1" = version ]; then echo 'Consul v2.0.3'; exit 0; fi
for arg in "$@"; do
  case "$arg" in -data-dir=*) /bin/chmod 0500 "${arg#-data-dir=}" || exit 12 ;; esac
done
echo candidate-refused-before-ready >&2
exit 27
"#,
    )
    .unwrap();
    m.scan(&[bin.parent().unwrap().to_owned()]).unwrap();
    select(&m, &bin);
    m.set_storage(&bin, &data).unwrap();
    let doc = m.read().unwrap();
    let mut config: Value = serde_json::from_str(&doc.text).unwrap();
    let mut sockets = Vec::new();
    for key in ["http", "server", "serf_lan", "serf_wan", "dns"] {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        config["ports"][key] = json!(socket.local_addr().unwrap().port());
        sockets.push(socket);
    }
    m.save(&config.to_string(), &doc.revision).unwrap();
    drop(sockets);
    let failed = m.control(ServiceAction::Start, Some(&bin)).unwrap_err();
    fs::set_permissions(&data, fs::Permissions::from_mode(0o700)).unwrap();
    assert!(
        failed.message.contains("candidate-refused-before-ready"),
        "{failed:?}"
    );
    assert!(failed.message.contains("os error 13"), "{failed:?}");
    assert_eq!(m.status().unwrap().pid, None);
    assert!(data.join(".flyenv-release").is_file());
}
