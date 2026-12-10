#![cfg(unix)]
use flyenv_module_api::{
    module::{ConfigProvider, InstallationProvider, LogProvider},
    preferences::{VersionPreferences, VersionPreferencesProvider},
};
use flyenv_redis::RedisModule;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
};

fn product(root: &Path) -> RedisModule {
    RedisModule::with_major_discovery(
        root,
        std::sync::Arc::new(flyenv_platform::version_cache::VersionCache::new(
            root.to_owned(),
        )),
        Default::default(),
    )
    .unwrap()
}
fn stub(prefix: &Path, version: &str) -> PathBuf {
    let bin = prefix.join("bin/redis-server");
    fs::create_dir_all(bin.parent().unwrap()).unwrap();
    fs::write(
        &bin,
        format!("#!/bin/sh\necho 'Redis server v={version}'\n"),
    )
    .unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
    bin.canonicalize().unwrap()
}
fn choose(module: &RedisModule, bin: &Path) {
    module
        .save_preferences(VersionPreferences {
            selected: bin.to_str().unwrap().into(),
            ..Default::default()
        })
        .unwrap();
}

#[test]
fn documents_are_bound_to_the_verified_major_and_survive_partial_initialization() {
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path().join("user data");
    let module = product(&data);
    let root = data.join("redis").canonicalize().unwrap();
    assert!(module.read().is_err());
    assert!(!root.join("instance").exists());
    let dirs = ["first", "second", "third"].map(|name| tmp.path().join(name));
    let seven = stub(&dirs[0], "7.2.1");
    let seven_later = stub(&dirs[1], "7.4.2");
    let eight = stub(&dirs[2], "8.6.0");
    module.scan(&dirs).unwrap();
    assert!(module.read().is_err());
    choose(&module, &seven);
    let first = module.read().unwrap();
    let first_target = module.document_target().unwrap();
    assert_eq!(first_target.major, 7);
    assert_eq!(first.path, root.join("redis-7.conf"));
    assert!(first.text.contains("timeout 300"));
    assert!(first.text.contains("save 900 1"));
    assert!(root.join("db-7").is_dir());
    let default = root.join("redis-7-default.conf");
    assert_eq!(fs::read_to_string(&default).unwrap(), first.text);
    fs::remove_file(&default).unwrap();
    let changed = format!("{}\n# user data", first.text);
    fs::write(&first.path, &changed).unwrap();
    assert_eq!(module.default_text().unwrap().unwrap(), first.text);
    assert_eq!(module.read().unwrap().text, changed);
    choose(&module, &seven_later);
    assert_eq!(module.read().unwrap().path, first.path);
    let old = module.read().unwrap();
    choose(&module, &eight);
    assert!(module.save(&changed, &old.revision).is_err());
    assert!(!root.join("redis-8.conf").exists());
    let newer = module.read().unwrap();
    assert_eq!(newer.path, root.join("redis-8.conf"));
    fs::write(&newer.path, &changed).unwrap();
    assert!(module.save(&changed, &old.revision).is_err());
    let current = module.document_target().unwrap();
    assert!(module.read_target(&first_target.kind).is_err());
    assert!(module.clear(&first_target.kind).is_err());
    assert!(!module.read_log(&current.kind, None).unwrap().exists);
    fs::write(root.join("redis-8.log"), "current").unwrap();
    assert!(module.clear("server").is_err());
    assert_eq!(
        module.clear(&current.kind).unwrap().path,
        root.join("redis-8.log")
    );
    fs::remove_file(&newer.path).unwrap();
    symlink(&first.path, &newer.path).unwrap();
    assert!(module.read().is_err());
    assert_eq!(fs::read_to_string(&first.path).unwrap(), changed);
    stub(&dirs[2], "9.0.0");
    assert!(module.document_target().is_err());
    assert!(!root.join("redis-9.conf").exists());
}

fn resp(port: u16, args: &[&str]) -> String {
    use std::io::{BufRead, BufReader, Read, Write};
    let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(3)))
        .unwrap();
    let mut query = format!("*{}\r\n", args.len());
    for arg in args {
        query.push_str(&format!("${}\r\n{}\r\n", arg.len(), arg));
    }
    stream.write_all(query.as_bytes()).unwrap();
    let mut reader = BufReader::new(stream);
    let mut header = String::new();
    reader.read_line(&mut header).unwrap();
    if let Some(n) = header.trim_end().strip_prefix('$') {
        let length = n.parse::<usize>().unwrap();
        let mut value = vec![0; length];
        reader.read_exact(&mut value).unwrap();
        String::from_utf8(value).unwrap()
    } else {
        header.trim_end().to_owned()
    }
}

#[test]
#[ignore = "requires FLYENV_TEST_REDIS_7 and FLYENV_TEST_REDIS_8 pointing to real redis-server binaries"]
fn two_real_majors_restore_rdb_and_aof_from_separate_data_roots() {
    use flyenv_module_api::{
        module::ServiceProvider,
        service::{Phase, ServiceAction},
    };
    let root = tempfile::tempdir().unwrap();
    let temp = root.path();
    let bins = ["FLYENV_TEST_REDIS_7", "FLYENV_TEST_REDIS_8"].map(|name| {
        PathBuf::from(std::env::var_os(name).expect(name))
            .canonicalize()
            .unwrap()
    });
    let dirs = bins.clone().map(|p| p.parent().unwrap().to_owned());
    let module = product(temp);
    let found = module.scan(&dirs).unwrap();
    for (idx, bin) in bins.iter().enumerate() {
        assert!(
            found
                .iter()
                .any(|row| row.bin == *bin && row.version.starts_with(&format!("{}.", 7 + idx)))
        );
    }
    let mut ports = Vec::new();
    let mut dumps = Vec::new();
    for (i, bin) in bins.iter().enumerate() {
        choose(&module, bin);
        let port = std::net::TcpListener::bind(("127.0.0.1", 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        ports.push(port);
        let doc = module.read().unwrap();
        let updated = doc.text.replace("port 6379", &format!("port {port}"));
        module.save(&updated, &doc.revision).unwrap();
        let started = module.control(ServiceAction::Start, Some(bin)).unwrap();
        assert_eq!(started.state, Phase::Running);
        assert!(
            resp(port, &["INFO", "SERVER"])
                .lines()
                .any(|v| v == format!("process_id:{}", started.pid.unwrap()))
        );
        assert_eq!(resp(port, &["SET", "major", &(7 + i).to_string()]), "+OK");
        assert_eq!(resp(port, &["SAVE"]), "+OK");
        if i == 0 {
            choose(&module, &bins[1]);
            assert!(
                module
                    .control(
                        ServiceAction::RestartSaved {
                            generation: started.generation
                        },
                        Some(&bins[1])
                    )
                    .is_err()
            );
            assert!(
                module
                    .control(ServiceAction::Restart, Some(&bins[1]))
                    .is_err()
            );
            assert_eq!(module.status().unwrap().pid, started.pid);
            choose(&module, bin);
        }
        module.control(ServiceAction::Stop, None).unwrap();
        let dump = temp.join(format!("redis/db-{}/dump.rdb", 7 + i));
        assert!(fs::metadata(&dump).unwrap().len() > 0);
        dumps.push(fs::read(&dump).unwrap());
        assert!(
            module
                .read_log(&module.document_target().unwrap().kind, None)
                .unwrap()
                .exists
        );
    }
    assert_eq!(
        fs::read(temp.join("redis/db-7/dump.rdb")).unwrap(),
        dumps[0]
    );
    drop(module);
    let module = product(temp);
    module.scan(&dirs).unwrap();
    for (i, bin) in bins.iter().enumerate() {
        choose(&module, bin);
        module.control(ServiceAction::Start, Some(bin)).unwrap();
        assert_eq!(resp(ports[i], &["GET", "major"]), (7 + i).to_string());
        module.control(ServiceAction::Stop, None).unwrap();
    }
    let mut manifests = Vec::new();
    for (i, bin) in bins.iter().enumerate() {
        choose(&module, bin);
        let doc = module.read().unwrap();
        let mut aof = doc
            .text
            .lines()
            .filter(|l| !l.starts_with("save "))
            .collect::<Vec<_>>()
            .join("\n");
        aof = aof.replace("appendonly no", "appendonly yes");
        aof.push_str("\nsave \"\"\n");
        module.save(&aof, &doc.revision).unwrap();
        module.control(ServiceAction::Start, Some(bin)).unwrap();
        assert_eq!(
            resp(ports[i], &["SET", "aof-key", &(7 + i).to_string()]),
            "+OK"
        );
        module.control(ServiceAction::Stop, None).unwrap();
        let manifest = temp.join(format!(
            "redis/db-{}/appendonlydir/appendonly.aof.manifest",
            7 + i
        ));
        assert!(fs::read_to_string(&manifest).unwrap().contains(".incr.aof"));
        manifests.push(fs::read(&manifest).unwrap());
        module.control(ServiceAction::Start, Some(bin)).unwrap();
        assert_eq!(resp(ports[i], &["GET", "aof-key"]), (7 + i).to_string());
        module.control(ServiceAction::Stop, None).unwrap();
    }
    assert_eq!(
        fs::read(temp.join("redis/db-7/appendonlydir/appendonly.aof.manifest")).unwrap(),
        manifests[0]
    );
    eprintln!("Redis 7/8: two independent RDB SAVE/GET and AOF-only SET/restart/GET runs passed");
}

#[test]
fn opening_both_modes_preserves_validation_state_and_existing_files() {
    const CHILD: &str = "FLYENV_TEST_REDIS_BOTH_MODES";
    if std::env::var_os(CHILD).is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "opening_both_modes_preserves_validation_state_and_existing_files",
            ])
            .env(CHILD, "1")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    for product_first in [false, true] {
        let tmp = tempfile::tempdir().unwrap();
        if product_first {
            drop(product(tmp.path()));
        }
        let old = RedisModule::open(tmp.path()).unwrap();
        let old_doc = old.read().unwrap();
        let changed = format!("{}\n# retained", old_doc.text);
        old.save(&changed, &old_doc.revision).unwrap();
        drop(old);
        let root = tmp.path().join("redis");
        fs::write(root.join("instance/pre-existing.rdb"), b"unchanged").unwrap();
        let next = product(tmp.path());
        assert!(next.read().is_err());
        assert!(!root.join("redis-7.conf").exists());
        assert_eq!(fs::read_to_string(old_doc.path).unwrap(), changed);
        assert_eq!(
            fs::read(root.join("instance/pre-existing.rdb")).unwrap(),
            b"unchanged"
        );
    }
}

#[test]
fn unsafe_data_bindings_fail_before_start_and_existing_files_survive() {
    use flyenv_module_api::module::CheckProvider;
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path().join("owned");
    let module = product(&data);
    let custom = tmp.path().join("tool");
    let bin = stub(&custom, "8.1.0");
    module.scan(&[custom]).unwrap();
    choose(&module, &bin);
    let config = module.read().unwrap();
    let root = config.path.parent().unwrap();
    let data = root.join("db-8");
    let other = tmp.path().join("unrelated.rdb");
    fs::write(&other, b"keep").unwrap();
    symlink(&other, data.join("dump.rdb")).unwrap();
    assert!(module.check(&bin).is_err());
    fs::remove_file(data.join("dump.rdb")).unwrap();
    fs::create_dir(data.join("appendonlydir")).unwrap();
    fs::write(
        data.join("appendonlydir/appendonly.aof.manifest"),
        "file ../unrelated.rdb seq 1 type b\n",
    )
    .unwrap();
    assert!(module.check(&bin).is_err());
    assert_eq!(fs::read(&other).unwrap(), b"keep");
    assert_eq!(fs::read_to_string(&config.path).unwrap(), config.text);
    assert!(
        module
            .save("include /other/file", &config.revision)
            .is_err()
    );
}

#[test]
#[ignore = "requires real Redis 7 and 8 binaries in the test environment"]
fn changing_selection_during_an_owned_restart_does_not_relaunch_the_stale_installation() {
    use flyenv_module_api::{
        module::ServiceProvider,
        service::{Phase, ServiceAction},
    };
    use std::{
        sync::Arc,
        thread,
        time::{Duration, Instant},
    };
    let root = tempfile::tempdir().unwrap();
    let module = Arc::new(product(root.path()));
    let bins = ["FLYENV_TEST_REDIS_7", "FLYENV_TEST_REDIS_8"].map(|name| {
        PathBuf::from(std::env::var_os(name).unwrap())
            .canonicalize()
            .unwrap()
    });
    let dirs = bins.clone().map(|p| p.parent().unwrap().to_owned());
    module.scan(&dirs).unwrap();
    choose(&module, &bins[0]);
    let port = std::net::TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let doc = module.read().unwrap();
    module
        .save(
            &doc.text.replace("port 6379", &format!("port {port}")),
            &doc.revision,
        )
        .unwrap();
    let first = module
        .control(ServiceAction::Start, Some(&bins[0]))
        .unwrap();
    let pid = first.pid.unwrap().to_string();
    assert_eq!(resp(port, &["PING"]), "+PONG");
    let signal = |name: &str| {
        std::process::Command::new("/bin/kill")
            .args([name, &pid])
            .status()
            .unwrap()
            .success()
    };
    assert!(signal("-STOP"));
    struct Resume<'a>(&'a dyn Fn(&str) -> bool);
    impl Drop for Resume<'_> {
        fn drop(&mut self) {
            (self.0)("-CONT");
        }
    }
    let resume = Resume(&signal);
    let m = module.clone();
    let a = bins[0].clone();
    let restart = thread::spawn(move || {
        m.control(
            ServiceAction::RestartSaved {
                generation: first.generation,
            },
            Some(&a),
        )
    });
    let deadline = Instant::now() + Duration::from_secs(3);
    while module.status().unwrap().state != Phase::Stopping && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    let stopping = module.status().unwrap().state == Phase::Stopping;
    if stopping {
        choose(&module, &bins[1]);
    }
    drop(resume);
    let result = restart.join().unwrap();
    let after = module.status().unwrap();
    module.control(ServiceAction::Stop, None).unwrap();
    assert!(stopping);
    assert!(
        result.is_err() && after.pid.is_none(),
        "late restart with B selected returned {:?}; observed {:?}",
        result,
        after
    );
}
