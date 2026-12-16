use super::*;
use flyenv_module_api::service::{Phase, ServiceAction};
use std::{
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    process::Command,
    time::{Duration, Instant},
};

#[test]
fn managed_files_lists_only_module_paths_without_initialization() -> Result<()> {
    let home = tempfile::tempdir()?;
    let module = N8n::new(
        home.path(),
        Arc::new(VersionCache::new(home.path().into())),
        Arc::default(),
    )?;
    let dir = &module.owner.path;
    let configs = module.managed_files(None, None, false)?;
    assert_eq!(
        configs,
        vec![
            ("n8n.env".to_string(), dir.join("n8n.env")),
            ("n8n.env.default".to_string(), dir.join("n8n.env.default"))
        ]
    );
    assert!(configs.iter().all(|(_, path)| !path.exists()));
    assert!(module.managed_files(None, None, true)?.is_empty());
    let logs = module.managed_files(Some(" 1. 2 "), None, true)?;
    assert_eq!(
        logs,
        vec![
            ("start-out".to_string(), dir.join("n8n-1.2-start-out.log")),
            (
                "start-error".to_string(),
                dir.join("n8n-1.2-start-error.log")
            )
        ]
    );
    assert!(logs.iter().all(|(_, path)| !path.exists()));
    assert!(module.managed_files(Some("../escape"), None, true).is_err());
    Ok(())
}

#[test]
#[ignore = "Requires an already installed local n8n and Node.js"]
fn real_n8n() -> Result<()> {
    let root = tempfile::tempdir()?;
    let root_path = root.path().canonicalize()?;
    let binary = fs::canonicalize(std::env::var_os("FLYENV_TEST_N8N").expect("FLYENV_TEST_N8N"))?;
    let node = fs::canonicalize(std::env::var_os("FLYENV_TEST_NODE").expect("FLYENV_TEST_NODE"))?;
    let status = Command::new(std::env::current_exe()?)
        .env_clear()
        .env("FLYENV_POC_HOME", &root_path)
        .env("HOME", &root_path)
        .env("CFFIXED_USER_HOME", &root_path)
        .env("PATH", "/usr/bin:/bin")
        .env("FLYENV_TEST_N8N", binary)
        .env("FLYENV_TEST_NODE", node)
        .args(["--exact", "tests::isolated_n8n", "--ignored", "--nocapture"])
        .status()?;
    assert!(status.success());
    Ok(())
}

#[test]
#[ignore = "Only invoked by real_n8n with isolated HOME"]
fn isolated_n8n() -> Result<()> {
    let root = PathBuf::from(std::env::var_os("FLYENV_POC_HOME").unwrap());
    assert_eq!(root, PathBuf::from(std::env::var_os("HOME").unwrap()));
    assert!(!root.join("n8n").exists());
    let module = N8n::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Default::default(),
    )?;
    let profile = module.profile(false)?;
    assert!(profile.fixture);
    let dir = profile.home.join("bin");
    fs::create_dir_all(&dir)?;
    let exe = dir.join("n8n");
    let quote = |name| {
        format!(
            "'{}'",
            std::env::var(name).unwrap().replace('\'', "'\"'\"'")
        )
    };
    fs::write(
        &exe,
        format!(
            "#!/bin/sh\nexec {} {} \"$@\"\n",
            quote("FLYENV_TEST_NODE"),
            quote("FLYENV_TEST_N8N")
        ),
    )?;
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o700))?;
    std::os::unix::fs::symlink(
        std::env::var_os("FLYENV_TEST_NODE").unwrap(),
        dir.join("node"),
    )?;
    let rows = module.scan(&[])?;
    assert_eq!(rows.len(), 1);
    let version = &rows[0].version;
    let file = module.read()?;
    let port = TcpListener::bind(("127.0.0.1", 0))?.local_addr()?.port();
    let broker = TcpListener::bind(("127.0.0.1", 0))?.local_addr()?.port();
    let text = format!(
        "N8N_PORT={port}\nN8N_HOST=127.0.0.1\nN8N_LISTEN_ADDRESS=127.0.0.1\nN8N_RUNNERS_BROKER_PORT={broker}\nN8N_RUNNERS_BROKER_LISTEN_ADDRESS=127.0.0.1\nN8N_DIAGNOSTICS_ENABLED=false\nN8N_VERSION_NOTIFICATIONS_ENABLED=false\nN8N_PERSONALIZATION_ENABLED=false\nN8N_TEMPLATES_ENABLED=false\nN8N_COMMUNITY_PACKAGES_ENABLED=false\nN8N_PUBLIC_API_DISABLED=true\nN8N_DISABLE_UI=true\nN8N_BLOCK_ENV_ACCESS_IN_NODE=true\n"
    );
    module.save(&text, &file.revision)?;
    let mut identity = None;
    for cycle in 0..2 {
        let status = module.control(ServiceAction::StartVersion, Some(&exe))?;
        eprintln!("Running");
        assert_eq!(status.state, Phase::Running);
        let pid = status.pid.unwrap();
        let until = Instant::now() + Duration::from_secs(60);
        loop {
            if let Ok(mut stream) = flyenv_core::web_panel::owned_connection(pid, port) {
                write!(
                    stream,
                    "GET /healthz HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
                )?;
                let mut line = String::new();
                BufReader::new(stream).read_line(&mut line)?;
                if line.contains(" 200 ") {
                    break;
                }
            }
            assert!(
                Instant::now() < until && module.status()?.state == Phase::Running,
                "n8n did not become healthy"
            );
            std::thread::sleep(Duration::from_millis(250));
        }
        eprintln!("Health passed");
        assert_eq!(
            module.web_url()?.unwrap(),
            format!("http://127.0.0.1:{port}/")
        );
        let db = profile.home.join(".n8n");
        assert!(db.join("database.sqlite").is_file());
        eprintln!("Before SQLite");
        let users = db::list(&db)?;
        eprintln!("Before stop");
        assert!(!users.revision.is_empty());
        assert_eq!(
            identity.get_or_insert_with(|| users.revision.clone()),
            &users.revision
        );
        assert_eq!(
            module.control(ServiceAction::Stop, None)?.state,
            Phase::Stopped
        );
        eprintln!("Before rebind");
        let _listener = TcpListener::bind(("127.0.0.1", port))?;
        println!(
            "n8n {version}, PID {pid}, loopback {port}, healthz 200, private SQLite rows {}, stopped, port rebound",
            users.rows.len()
        );
        if cycle == 0 {
            assert_eq!(module.choose(&db, true)?, db);
        }
        assert!(!db.join(".n8n/database.sqlite").exists());
        if cycle == 1 {
            let revision = module.read()?.revision;
            let target = reset::target(&db, &revision)?;
            assert!(reset::remove(&db, &revision, &target)?);
            assert!(!db.join("database.sqlite").exists());
            eprintln!("Private database reset after second stop");
        }
    }
    Ok(())
}

#[test]
fn restart_failure_recovery_and_explicit_stop() -> Result<()> {
    let root = tempfile::tempdir()?;
    let path = root.path().canonicalize()?;
    let status = Command::new(std::env::current_exe()?)
        .env_clear()
        .env("FLYENV_POC_HOME", &path)
        .env("HOME", &path)
        .env("PATH", "/usr/bin:/bin")
        .env("FLYENV_TEST_SENTINEL", "inherited")
        .args([
            "--exact",
            "tests::isolated_lifecycle",
            "--ignored",
            "--nocapture",
        ])
        .status()?;
    assert!(status.success());
    Ok(())
}

#[test]
#[ignore = "Only through restart_failure_recovery_and_explicit_stop"]
fn isolated_lifecycle() -> Result<()> {
    let root = PathBuf::from(std::env::var_os("FLYENV_POC_HOME").unwrap());
    assert_eq!(root, PathBuf::from(std::env::var_os("HOME").unwrap()));
    assert!(!root.join("n8n").exists());
    let module = Arc::new(N8n::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Default::default(),
    )?);
    let profile = module.profile(false)?;
    assert!(profile.fixture);
    let dir = profile.home.join("bin");
    fs::create_dir_all(&dir)?;
    let exe = dir.join("n8n");
    fs::write(
        &exe,
        r#"#!/bin/sh
test "$PWD" = "$HOME/bin" || exit 5
test -z "$FLYENV_TEST_SENTINEL" || exit 6
case "$1" in
 --version) echo 'v02.013.2' >&2 ;;
 start) test "$TEST_STAGE" != 'fail' || exit 7
        echo "$TEST_STAGE" > "$HOME/stage"
        exec /bin/sleep 90 ;;
 *) exit 8 ;;
esac
"#,
    )?;
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o700))?;
    assert_eq!(module.scan(&[])?[0].version, "2.13.2");
    module.save_preferences(VersionPreferences {
        selected: exe.to_str().unwrap().into(),
        ..Default::default()
    })?;
    let save = |text: &str| module.save(text, &module.read()?.revision);
    let start = |action| module.control(action, Some(&exe));
    save("HOME=/tmp\n")?;
    assert!(start(ServiceAction::Start).is_err());
    save("TEST_STAGE=first\n")?;
    let before = start(ServiceAction::Start)?;
    let restart = |generation| start(ServiceAction::RestartSaved { generation });
    save("TEST_STAGE=second\n")?;
    let after = restart(before.generation)?;
    assert_ne!(before.pid, after.pid);
    assert_eq!(
        fs::read_to_string(profile.home.join("stage"))?.trim(),
        "second"
    );
    assert!(restart(before.generation).is_err());
    assert_eq!(module.status()?.pid, after.pid);
    save("TEST_STAGE=fail\n")?;
    assert!(restart(after.generation).is_err());
    let restored = module.status()?;
    assert_eq!(restored.state, Phase::Running);
    assert_ne!(after.pid, restored.pid);
    assert_eq!(
        fs::read_to_string(profile.home.join("stage"))?.trim(),
        "second"
    );
    save("TEST_STAGE=third\n")?;
    let background = module.clone();
    let worker = std::thread::spawn(move || {
        background.control(
            ServiceAction::RestartSaved {
                generation: restored.generation,
            },
            Some(&exe),
        )
    });
    let until = Instant::now() + Duration::from_secs(8);
    while module.status()?.state != Phase::Starting {
        assert!(Instant::now() < until);
        std::thread::sleep(Duration::from_millis(25));
    }
    let stopped = module.control(ServiceAction::Stop, None)?;
    assert_eq!(stopped.state, Phase::Stopped);
    assert_eq!(worker.join().unwrap().unwrap_err().code, "superseded");
    assert_eq!(module.status()?.state, Phase::Stopped);
    Ok(())
}
