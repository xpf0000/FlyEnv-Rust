#![cfg(target_os = "macos")]

use flyenv_module_api::{
    module::{ConfigProvider, InstallationProvider, ServiceProvider, SoftwareModule},
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{Phase, ServiceAction},
};
use flyenv_platform::{
    command::command_output, discovery_env::DiscoveryEnvironment, version_cache::VersionCache,
};
use flyenv_shared::Result;
use flyenv_temporal::{Cli, Distribution, Server, TemporalModule};
use std::{
    env, fs,
    net::{Ipv4Addr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    time::Duration,
};

fn prepare<D: Distribution>(
    root: &Path,
    binary: &Path,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
) -> Result<TemporalModule<D>> {
    let app = TemporalModule::new(root, cache, environment)?;
    let directory = binary.parent().unwrap();
    let rows = app.scan(&[directory.to_owned()])?;
    assert!(rows.iter().any(|row| row.bin == binary));
    app.save_preferences(VersionPreferences {
        selected: binary.to_str().unwrap().into(),
        dirs: vec![directory.to_owned()],
        ..Default::default()
    })?;
    Ok(app)
}

fn temporal(cli: &Path, home: &Path, port: u16, args: &[&str]) -> Result<String> {
    let mut command = Command::new(cli);
    command
        .current_dir(home)
        .env_clear()
        .env("HOME", home)
        .env("TMPDIR", home)
        .env("PATH", "/usr/bin:/bin")
        .args(args)
        .args(["--address", &format!("127.0.0.1:{port}")]);
    let output = command_output(&mut command, Duration::from_secs(10))?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(String::from_utf8(output.stdout).unwrap())
}

fn official_binary(env_var: &str) -> PathBuf {
    PathBuf::from(
        env::var_os(env_var).expect("set the absolute path to the verified official macOS binary"),
    )
    .canonicalize()
    .unwrap()
}

#[test]
#[ignore = "Requires verified precompiled Temporal Server and CLI macOS binaries"]
fn supervised_instances_keep_independent_sqlite_histories() -> Result<()> {
    let root = tempfile::tempdir()?;
    let root = root.path().canonicalize()?;
    let cli_bin = official_binary("FLYENV_TEST_TEMPORAL_CLI");
    let server_bin = official_binary("FLYENV_TEST_TEMPORAL_SERVER");
    let cache = Arc::new(VersionCache::new(root.clone()));
    let environment = Arc::new(DiscoveryEnvironment::default());
    let cli = prepare::<Cli>(&root, &cli_bin, cache.clone(), environment.clone())?;
    let server = prepare::<Server>(&root, &server_bin, cache, environment)?;
    let sockets = (0..12)
        .map(|_| TcpListener::bind((Ipv4Addr::LOCALHOST, 0)))
        .collect::<std::io::Result<Vec<_>>>()?;
    let ports = sockets
        .iter()
        .map(|sock| sock.local_addr().map(|addr| addr.port()))
        .collect::<std::io::Result<Vec<_>>>()?;
    drop(sockets);
    let doc = cli.read()?;
    let dev = doc
        .text
        .replace("port=7233", &format!("port={}", ports[0]))
        .replace("http-port=7243", &format!("http-port={}", ports[1]))
        .replace("ui-port=8233", &format!("ui-port={}", ports[2]));
    cli.save(&dev, &doc.revision)?;
    let doc = server.read()?;
    let mut standalone = doc.text.replace(
        "  worker:\n    rpc:\n",
        "  worker:\n    rpc:\n      bindOnLocalHost: true\n",
    );
    // Substitute unique placeholders first, so a chosen port cannot be replaced as a default.
    let defaults = [
        "7233", "7243", "7234", "7235", "6933", "6934", "6935", "6939", "7936",
    ];
    for (idx, default) in defaults.iter().enumerate() {
        standalone = standalone.replace(default, &format!("{{private:{idx}}}"));
    }
    for (idx, port) in ports[3..].iter().enumerate() {
        standalone = standalone.replace(&format!("{{private:{idx}}}"), &port.to_string());
    }
    server.save(&standalone, &doc.revision)?;

    let dev = cli.control(ServiceAction::Start, Some(&cli_bin))?;
    assert_eq!(dev.state, Phase::Running);
    let web = cli
        .operations()
        .into_iter()
        .find(|op| op.name == "webUrl")
        .unwrap()
        .invoke("{}")?;
    assert_eq!(web, format!("\"http://127.0.0.1:{}/\"", ports[2]));
    println!("CLI running {:?}, owned Web UI {}", dev.pid, ports[2]);

    let hosted = server.control(ServiceAction::Start, Some(&server_bin))?;
    assert_eq!(hosted.state, Phase::Running);
    println!("Server running {:?} alongside CLI", hosted.pid);
    temporal(
        &cli_bin,
        &root,
        ports[3],
        &["operator", "namespace", "create", "--namespace", "default"],
    )?;
    for (port, name) in [
        (ports[0], "flyenv-dev-sqlite"),
        (ports[3], "flyenv-server-sqlite"),
    ] {
        temporal(
            &cli_bin,
            &root,
            port,
            &[
                "workflow",
                "start",
                "--type",
                "FlyEnvProbe",
                "--task-queue",
                "flyenv-private",
                "--workflow-id",
                name,
            ],
        )?;
    }
    assert_eq!(
        cli.control(ServiceAction::Stop, Some(&cli_bin))?.state,
        Phase::Stopped
    );
    assert_eq!(
        server
            .control(ServiceAction::Stop, Some(&server_bin))?
            .state,
        Phase::Stopped
    );
    for port in &ports {
        assert!(
            TcpStream::connect((Ipv4Addr::LOCALHOST, *port)).is_err(),
            "still listening on {port}"
        );
    }
    assert!(fs::metadata(root.join("temporal-cli/data/dev.db"))?.len() > 0);
    for database in ["default.db", "visibility.db"] {
        assert!(fs::metadata(root.join("temporal/data").join(database))?.len() > 0);
    }
    let dev = cli.control(ServiceAction::Start, Some(&cli_bin))?;
    let hosted = server.control(ServiceAction::Start, Some(&server_bin))?;
    assert_eq!(dev.state, Phase::Running);
    assert_eq!(hosted.state, Phase::Running);
    for (port, name) in [
        (ports[0], "flyenv-dev-sqlite"),
        (ports[3], "flyenv-server-sqlite"),
    ] {
        let history = temporal(
            &cli_bin,
            &root,
            port,
            &[
                "workflow",
                "show",
                "--workflow-id",
                name,
                "--output",
                "json",
            ],
        )?;
        assert!(
            history.contains("EVENT_TYPE_WORKFLOW_EXECUTION_STARTED")
                || history.contains("WorkflowExecutionStarted")
        );
    }
    cli.shutdown()?;
    server.shutdown()?;
    for port in &ports {
        assert!(
            TcpStream::connect((Ipv4Addr::LOCALHOST, *port)).is_err(),
            "still listening on {port}"
        );
    }
    println!(
        "Both Temporal providers restarted, read persisted workflow histories and released every assigned listener"
    );
    Ok(())
}

#[test]
#[ignore = "Installs a publisher-verified macOS archive in a temporary app root"]
fn installs_official_server_from_verified_cache() -> Result<()> {
    use flyenv_module_api::{download::TransferState, module::VersionProvider};
    use std::{thread, time::Instant};

    let scratch = tempfile::tempdir()?;
    let root = scratch.path().canonicalize()?;
    let cache = Arc::new(VersionCache::new(root.clone()));
    let server =
        TemporalModule::<Server>::new(&root, cache, Arc::new(DiscoveryEnvironment::default()))?;
    let source = env::var_os("FLYENV_TEST_TEMPORAL_SERVER_ARCHIVE")
        .expect("set the path to the official macOS Temporal Server 1.32.3 archive");
    let destination = root.join("temporal/cache");
    fs::create_dir_all(&destination)?;
    fs::write(
        destination.join(flyenv_core::download::github_release::CACHE),
        r#"["1.32.3"]"#,
    )?;
    fs::copy(source, destination.join("temporal-server-1.32.3.tar.gz"))?;
    server.catalog()?;
    server.install("1.32.3")?;
    let wait = Instant::now() + Duration::from_secs(80);
    loop {
        let current = server.progress()?;
        match current.state {
            TransferState::Installed => break,
            TransferState::Downloading | TransferState::Verifying | TransferState::Installing
                if Instant::now() < wait =>
            {
                thread::sleep(Duration::from_millis(100));
            }
            _ => {
                return Err(flyenv_shared::Error::new(
                    "download",
                    format!("{current:?}"),
                ));
            }
        }
    }
    let rows = server.scan(&[])?;
    assert!(
        rows.iter()
            .any(|row| row.version == "1.32.3" && row.source == "PoC")
    );
    Ok(())
}
