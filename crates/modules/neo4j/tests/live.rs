#![cfg(target_os = "macos")]

use flyenv_module_api::{
    download::TransferState,
    module::{
        ConfigProvider, InstallationProvider, ServiceProvider, SoftwareModule, VersionProvider,
    },
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{Installation, Phase, ServiceAction},
};
use flyenv_neo4j::Neo4jModule;
use flyenv_platform::{
    command::command_output, discovery_env::DiscoveryEnvironment, java, version_cache::VersionCache,
};
use flyenv_shared::{Error, Result};
use std::{
    env, fs,
    net::{Ipv4Addr, Ipv6Addr, TcpListener, TcpStream},
    path::PathBuf,
    process::Command,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

#[test]
#[ignore = "Requires an official verified Neo4j Community archive and a compatible macOS JDK"]
fn managed_community_preserves_real_cypher_data() -> Result<()> {
    let release = env::var("FLYENV_TEST_NEO4J_RELEASE").unwrap_or_else(|_| "5.26.35".into());
    let scratch = tempfile::tempdir()?;
    let root = scratch
        .path()
        .canonicalize()?
        .join(if release == "2026.11.0" {
            "Neo4j 私有 profile"
        } else {
            "Neo4j private profile"
        });
    fs::create_dir(&root)?;
    let archive = PathBuf::from(env::var_os("FLYENV_TEST_NEO4J_ARCHIVE").unwrap());
    let jdk = PathBuf::from(env::var_os("FLYENV_TEST_NEO4J_JDK").unwrap()).canonicalize()?;
    let java_bin = jdk.join("bin/java");
    let version = java::version(command_output(
        &mut java::probe(&java_bin, &jdk),
        Duration::from_secs(8),
    )?)?;
    assert!(matches!(java::major(&version), Some(21 | 25)));
    let candidate = Installation {
        version,
        bin: java_bin,
        install_dir: jdk.clone(),
        source: "Custom".into(),
        in_path: false,
        in_environment: false,
        aliases: Vec::new(),
        components: Default::default(),
        paths: Default::default(),
    };
    let app = Neo4jModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Arc::new(DiscoveryEnvironment::default()),
        Arc::new(move |_| Ok(vec![candidate.clone()])),
    )?;
    let cache = root.join("neo4j/cache");
    fs::create_dir_all(&cache)?;
    fs::write(
        cache.join(flyenv_core::download::github_release::CACHE),
        format!("[\"{release}\"]"),
    )?;
    fs::copy(&archive, cache.join(format!("neo4j-{release}.tar.gz")))?;
    app.catalog()?;
    app.install(&release)?;
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        let progress = app.progress()?;
        match progress.state {
            TransferState::Installed => break,
            TransferState::Downloading | TransferState::Verifying | TransferState::Installing
                if Instant::now() < deadline =>
            {
                thread::sleep(Duration::from_millis(150))
            }
            _ => return Err(Error::new("download", format!("{progress:?}"))),
        }
    }
    let rows = app.scan(&[])?;
    let selected = rows
        .iter()
        .find(|entry| entry.source == "PoC" && entry.version == release)
        .ok_or_else(|| Error::new("test", "Verified Neo4j installation was not discovered"))?;
    let bin = &selected.bin;
    let installed = &selected.install_dir;
    app.save_preferences(VersionPreferences {
        selected: bin.to_str().unwrap().into(),
        ..Default::default()
    })?;
    let first = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let second = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let http = first.local_addr()?.port();
    let bolt = second.local_addr()?.port();
    drop((first, second));
    let file = app.read()?;
    let conf_dir = file.path.parent().unwrap();
    let instance = conf_dir.parent().unwrap();
    let run = instance.join("run");
    assert!(
        file.text
            .contains(&format!("server.directories.run={}", run.display()))
    );
    let mut contents = file.text;
    for (key, value) in [
        ("server.default_listen_address", "127.0.0.1".into()),
        ("server.http.listen_address", format!("127.0.0.1:{http}")),
        ("server.http.enabled", "true".into()),
        ("server.bolt.listen_address", format!("0.0.0.0:{bolt}")),
        ("server.memory.heap.initial_size", "512m".into()),
        ("server.memory.heap.max_size", "512m".into()),
        ("server.memory.pagecache.size", "256m".into()),
        ("dbms.usage_report.enabled", "false".into()),
    ] {
        let prefix = format!("{key}=");
        contents = contents
            .lines()
            .filter(|line| !line.trim().starts_with(&prefix))
            .collect::<Vec<_>>()
            .join("\n");
        contents.push_str(&format!("\n{prefix}{value}\n"));
    }
    if release == "2026.11.0" {
        contents
            .push_str("server.fleet_discovery.enabled=false\ndbms.fleet_manager.enabled=false\n");
    }
    let outside_pid = root.join("unexpected.pid");
    let unsafe_config = format!(
        "{contents}internal.server.directories.pid_\\u0066ile : {}\n",
        outside_pid.display()
    );
    let attempted = app.save(&unsafe_config, &file.revision)?;
    let rejected = app.control(ServiceAction::Start, Some(bin)).unwrap_err();
    assert_eq!(rejected.code, "ownership");
    assert!(!outside_pid.exists());
    println!("Neo4j rejected an out-of-instance PID property with an escaped key");
    let saved = app.save(&contents, &attempted.revision)?;
    let private = root.join("test-home");
    fs::create_dir(&private)?;
    let command = |name: &str| {
        let mut cmd = Command::new(installed.join("bin").join(name));
        cmd.env_clear()
            .current_dir(installed)
            .env("HOME", &private)
            .env("TMPDIR", &private)
            .env("JAVA_HOME", &jdk)
            .env("NEO4J_HOME", installed)
            .env("NEO4J_CONF", conf_dir)
            .env("NEO4J_CONFIG_FILE_CHARSET", "UTF-8")
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin");
        cmd
    };
    let password = format!(
        "FlyEnv-local-{}",
        scratch.path().file_name().unwrap().to_string_lossy()
    );
    checked(command("neo4j-admin").args(["dbms", "set-initial-password", &password]))?;
    let cypher = |address: &str, query| {
        checked(
            command("cypher-shell")
                .env("NEO4J_USERNAME", "neo4j")
                .env("NEO4J_PASSWORD", &password)
                .args([
                    "--address",
                    &format!("bolt://{address}:{bolt}"),
                    "--format",
                    "plain",
                    query,
                ]),
        )
    };
    let start = || {
        app.control(ServiceAction::Start, Some(bin))
            .map_err(|error| {
                let logs = ["start-error.log", "start-out.log"].map(|name| {
                    let path = instance.join("logs").join(name);
                    fs::read_to_string(path).map_or_else(
                        |err| err.to_string(),
                        |text| text.lines().rev().take(8).collect::<Vec<_>>().join("\n"),
                    )
                });
                Error::new(
                    error.code,
                    format!("{}\n{}\n{}", error.message, logs[0], logs[1]),
                )
            })
    };
    let before = start()?;
    println!("Neo4j started with an IPv4 HTTP listener and a wildcard Bolt listener");
    assert_eq!(before.state, Phase::Running);
    assert!(run.join("neo4j.pid").is_file());
    assert!(!installed.join("run/neo4j.pid").exists());
    let web = app
        .operations()
        .into_iter()
        .find(|operation| operation.name == "webUrl")
        .unwrap();
    assert_eq!(web.invoke("{}")?, format!("\"http://127.0.0.1:{http}/\""));
    cypher("127.0.0.1", "CREATE (:FlyEnvProbe {value: 52635});")?;
    let stop = Instant::now();
    assert_eq!(
        app.control(ServiceAction::Stop, Some(bin))?.state,
        Phase::Stopped
    );
    println!(
        "Neo4j JVM {:?} released its ports after {:.2} seconds",
        before.pid,
        stop.elapsed().as_secs_f32()
    );
    for port in [http, bolt] {
        assert!(
            TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err(),
            "port {port} remains occupied"
        );
    }

    let without_http = contents
        .replace("server.http.enabled=true", "server.http.enabled: false")
        .replace(
            &format!("server.bolt.listen_address=0.0.0.0:{bolt}"),
            &format!("server.bolt.listen_address : [::1]:{bolt}"),
        );
    let saved = app.save(&without_http, &saved.revision)?;
    let after = start()?;
    assert_eq!(after.state, Phase::Running);
    assert_ne!(before.pid, after.pid);
    assert_eq!(web.invoke("{}")?, "null");
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, http)).is_err());
    println!("Neo4j restarted with IPv6 Bolt and HTTP disabled by a colon-separated property");
    assert!(cypher("[::1]", "MATCH (n:FlyEnvProbe) RETURN n.value;")?.contains("52635"));
    let package = app
        .catalog()?
        .into_iter()
        .find(|entry| entry.version == release)
        .unwrap();
    assert!(package.installed);
    app.uninstall_confirmed(&release, package.removal_identity.as_deref())?;
    assert!(!installed.exists());
    assert_eq!(fs::read_to_string(&saved.path)?, saved.text);
    assert!(instance.join("data/databases/neo4j").is_dir());
    for port in [http, bolt] {
        assert!(
            TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err(),
            "port {port} remains occupied"
        );
    }
    assert!(TcpStream::connect((Ipv6Addr::LOCALHOST, bolt)).is_err());
    println!(
        "Neo4j read its persisted Cypher result after reopening and retained its private instance after actual removal"
    );
    Ok(())
}

fn checked(command: &mut Command) -> Result<String> {
    let output = command_output(command, Duration::from_secs(45))?;
    if !output.status.success() {
        return Err(Error::new("test", String::from_utf8_lossy(&output.stderr)));
    }
    String::from_utf8(output.stdout).map_err(|err| Error::new("test", err))
}
