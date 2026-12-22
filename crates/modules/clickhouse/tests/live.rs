#![cfg(target_os = "macos")]

use flyenv_clickhouse::ClickHouseModule;
use flyenv_module_api::{
    module::{ConfigProvider, InstallationProvider, ServiceProvider, SoftwareModule},
    service::{Phase, ServiceAction},
};
use flyenv_platform::{discovery_env::DiscoveryEnvironment, version_cache::VersionCache};
use std::{
    env, fs,
    net::{Ipv4Addr, TcpListener},
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    time::Duration,
};

fn port() -> u16 {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn query(bin: &Path, port: u16, sql: &str) -> String {
    let output = Command::new(bin)
        .args([
            "client",
            "--host",
            "127.0.0.1",
            "--port",
            &port.to_string(),
            "--user",
            "default",
            "--password",
            "private-fixture",
            "--query",
            sql,
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn check_panel_auth() {
    use reqwest::{StatusCode, blocking::Client, header};
    use serde_json::{Value, json};

    let client = Client::new();
    let base = "http://127.0.0.1:3488/api/auth";
    let available: Value = client
        .get(format!("{base}/connections"))
        .send()
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .unwrap();
    let rows = available["connections"].as_array().unwrap();
    let connection = rows
        .iter()
        .find(|row| row["name"] == "FlyEnv ClickHouse")
        .unwrap();
    let id = connection["id"].as_str().unwrap();
    let login = |password: &str| {
        client
            .post(format!("{base}/login"))
            .json(&json!({"connectionId": id, "username": "default", "password": password}))
            .send()
            .unwrap()
    };
    assert_eq!(
        login("wrong-fixture-password").status(),
        StatusCode::UNAUTHORIZED
    );
    let login = login("private-fixture").error_for_status().unwrap();
    let cookie = login
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .filter(|value| value.starts_with("chui_session="))
        .unwrap();
    let session: Value = client
        .get(format!("{base}/session"))
        .header(header::COOKIE, cookie)
        .send()
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .unwrap();
    assert!(session["authenticated"].as_bool().unwrap_or_default());
    println!("CH-UI rejected an incorrect ClickHouse password and accepted the configured user");
}

#[test]
#[ignore = "Uses two installed upstream macOS binaries and optional verified CH-UI cache"]
fn two_clickhouses_share_private_documents_and_reopen() {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path().canonicalize().unwrap();
    let first = PathBuf::from(env::var_os("FLYENV_TEST_CLICKHOUSE_LTS").unwrap())
        .canonicalize()
        .unwrap();
    let second = PathBuf::from(env::var_os("FLYENV_TEST_CLICKHOUSE_STABLE").unwrap())
        .canonicalize()
        .unwrap();
    let app = ClickHouseModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Arc::new(DiscoveryEnvironment::default()),
    )
    .unwrap();
    let rows = app
        .scan(&[
            first.parent().unwrap().into(),
            second.parent().unwrap().into(),
        ])
        .unwrap();
    assert!(rows.iter().any(|row| row.bin == first));
    assert!(rows.iter().any(|row| row.bin == second));
    let http = port();
    let tcp = loop {
        let candidate = port();
        if candidate != http {
            break candidate;
        }
    };
    let config = app.read_target("config.xml").unwrap();
    let desired = config
        .text
        .replace(">8123<", &format!(">{http}<"))
        .replace(">9000<", &format!(">{tcp}<"));
    app.save(&desired, &config.revision).unwrap();
    let users = app.read_target("users.xml").unwrap();
    app.save(
        &users.text.replace(
            "<password></password>",
            "<password>private-fixture</password>",
        ),
        &users.revision,
    )
    .unwrap();

    let before = app.control(ServiceAction::Start, Some(&first)).unwrap();
    assert_eq!(before.state, Phase::Running);
    println!(
        "ClickHouse first PID {:?}, HTTP {http}, TCP {tcp}",
        before.pid
    );
    query(
        &first,
        tcp,
        "CREATE TABLE migration_probe (id UInt32) ENGINE = MergeTree ORDER BY id",
    );
    query(&first, tcp, "INSERT INTO migration_probe VALUES (26)");
    assert_eq!(query(&first, tcp, "SELECT id FROM migration_probe"), "26\n");

    if let Some(path) = env::var_os("FLYENV_TEST_CH_UI_CACHE") {
        let cache = root.join("clickhouse/ch-ui/cache");
        fs::create_dir_all(&cache).unwrap();
        let cached = cache.join("ch-ui-2.35.0.bin");
        fs::copy(path, &cached).unwrap();
        let original_cache_time = cached.metadata().unwrap().modified().unwrap();
        let url = app
            .operations()
            .into_iter()
            .find(|op| op.name == "openPanel")
            .unwrap()
            .invoke("{}")
            .unwrap();
        assert_eq!(url, "\"http://127.0.0.1:3488\"");
        let response = reqwest::blocking::get("http://127.0.0.1:3488/").unwrap();
        assert!(response.status().is_success());
        assert_eq!(
            cached.metadata().unwrap().modified().unwrap(),
            original_cache_time
        );
        check_panel_auth();
    }

    let escaped = root.join("other");
    let invalid = desired.replace(
        &format!("<path>{}/data/</path>", root.join("clickhouse").display()),
        &format!("<path>{}/</path>", escaped.display()),
    );
    assert_ne!(invalid, desired);
    let snapshot = app.read().unwrap();
    assert!(app.save(&invalid, &snapshot.revision).is_err());
    assert!(!escaped.exists());
    assert_eq!(app.status().unwrap().pid, before.pid);

    let taken = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let wrong = desired.replace(
        &format!(">{http}<"),
        &format!(">{}<", taken.local_addr().unwrap().port()),
    );
    let saved = app.read().unwrap();
    let wrong = app.save(&wrong, &saved.revision).unwrap();
    assert!(app.control(ServiceAction::Start, Some(&second)).is_err());
    assert_eq!(app.status().unwrap().pid, before.pid);
    assert_eq!(query(&first, tcp, "SELECT id FROM migration_probe"), "26\n");
    app.save(&desired, &wrong.revision).unwrap();

    // Merged overrides must be rejected before stopping the first server.
    let overrides = root.join("clickhouse/config.d");
    fs::create_dir(&overrides).unwrap();
    let fragment = overrides.join("local.xml");
    fs::write(
        &fragment,
        "<clickhouse><http_port replace='1'>1</http_port></clickhouse>",
    )
    .unwrap();
    assert!(app.control(ServiceAction::Start, Some(&second)).is_err());
    assert_eq!(app.status().unwrap().pid, before.pid);
    fs::remove_file(fragment).unwrap();

    // Valid XML, rejected by the real engine after the switch has begun.
    let version = app.read().unwrap();
    let bad = app
        .save(
            &desired.replace(">information<", ">invalid_logging_level<"),
            &version.revision,
        )
        .unwrap();
    let failure = app
        .control(ServiceAction::Start, Some(&second))
        .unwrap_err();
    println!("late failure: {failure:?}");
    assert!(app.status().unwrap().pid.is_none());
    for p in [http, tcp] {
        assert!(std::net::TcpStream::connect((Ipv4Addr::LOCALHOST, p)).is_err());
    }
    app.save(&desired, &bad.revision).unwrap();
    let after = app.control(ServiceAction::Start, Some(&second)).unwrap();
    assert_eq!(after.state, Phase::Running);
    assert_ne!(after.pid, before.pid);
    println!("ClickHouse switched to PID {:?}", after.pid);
    assert_eq!(
        query(&second, tcp, "SELECT id FROM migration_probe"),
        "26\n"
    );
    assert!(
        std::net::TcpStream::connect_timeout(
            &(Ipv4Addr::LOCALHOST, 3488).into(),
            Duration::from_secs(1),
        )
        .is_err()
    );
    app.control(ServiceAction::Stop, None).unwrap();
    assert!(app.status().unwrap().pid.is_none());
}

#[test]
#[ignore = "Publishes the verified official ClickHouse 26.3.77.6 macOS precompiled executable"]
fn verified_release_is_published_and_removed_without_data() {
    use flyenv_module_api::{download::TransferState, module::VersionProvider};
    use std::{thread, time::Instant};

    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path().canonicalize().unwrap();
    let app = ClickHouseModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Arc::new(DiscoveryEnvironment::default()),
    )
    .unwrap();
    let version = "26.3.77.6-lts";
    // The rotating upstream feed may no longer list this historical LTS.
    // Pin the catalog only. Asset metadata and SHA-256 still come from GitHub.
    let catalog_dir = root.join("clickhouse/cache");
    fs::create_dir_all(&catalog_dir).unwrap();
    fs::write(
        catalog_dir.join("versions-mac-arm64.json"),
        format!("[\"{version}\"]"),
    )
    .unwrap();
    let rows = app.catalog().unwrap();
    let selected = rows.iter().find(|row| row.version == version).unwrap();
    assert!(!selected.installed && !selected.managed);
    let cache = root.join(format!("clickhouse/cache/clickhouse-{version}.bin"));
    let cached = env::var_os("FLYENV_TEST_CLICKHOUSE_ARCHIVE");
    if let Some(archive) = &cached {
        fs::copy(archive, &cache).unwrap();
    } else {
        // Reject a corrupt cache hit before downloading the real release.
        fs::write(&cache, b"not a ClickHouse executable").unwrap();
    }
    app.install(version).unwrap();
    let deadline = Instant::now() + Duration::from_secs(900);
    loop {
        let status = app.progress().unwrap();
        if status.state == TransferState::Installed {
            println!(
                "ClickHouse {version} transferred {} bytes; SHA-256 {:?}",
                status.bytes, status.sha256
            );
            assert_eq!(cached.is_some(), status.bytes == 0);
            if cfg!(target_arch = "aarch64") {
                assert_eq!(
                    status.sha256.as_deref(),
                    Some("3e7aad1eb247b637646bc0ee7f1ea5e250942bd498319fd0f01f235255394738")
                );
            }
            break;
        }
        assert!(
            matches!(
                status.state,
                TransferState::Downloading | TransferState::Verifying | TransferState::Installing
            ) && Instant::now() < deadline,
            "{status:?}"
        );
        thread::sleep(Duration::from_millis(80));
    }
    let executable = root.join(format!(
        "clickhouse/packages/clickhouse-{version}/clickhouse"
    ));
    let rows = app.scan(&[]).unwrap();
    assert!(
        rows.iter()
            .any(|row| row.bin == executable && row.version == "26.3.77.6")
    );
    assert_eq!(
        env::var_os("FLYENV_TEST_CLICKHOUSE_ARCHIVE")
            .map(|p| fs::metadata(p).unwrap().len())
            .unwrap_or(170_941_781),
        cache.metadata().unwrap().len()
    );
    assert!(executable.metadata().unwrap().len() > cache.metadata().unwrap().len());
    let config = app.read().unwrap();
    let sentinel = root.join("clickhouse/data/test-provenance");
    fs::write(&sentinel, b"keep").unwrap();
    let current = app
        .catalog()
        .unwrap()
        .into_iter()
        .find(|row| row.version == version)
        .unwrap();
    assert!(current.installed && current.managed);
    let http = port();
    let tcp = loop {
        let candidate = port();
        if candidate != http {
            break candidate;
        }
    };
    let text = config
        .text
        .replace(">8123<", &format!(">{http}<"))
        .replace(">9000<", &format!(">{tcp}<"));
    app.save(&text, &config.revision).unwrap();
    let active = app
        .control(ServiceAction::Start, Some(&executable))
        .unwrap();
    assert_eq!(active.state, Phase::Running);
    assert!(app.uninstall_confirmed(version, Some("forged")).is_err());
    assert_eq!(app.status().unwrap().pid, active.pid);
    app.uninstall_confirmed(version, current.removal_identity.as_deref())
        .unwrap();
    assert_eq!(app.status().unwrap().state, Phase::Stopped);
    assert!(!executable.exists());
    assert!(cache.is_file() && config.path.is_file() && sentinel.is_file());
}

#[test]
#[ignore = "Reads the current macOS catalog and verifies the offline list"]
fn current_releases_are_sorted_pinned_and_cached() {
    use flyenv_module_api::module::VersionProvider;
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let app = ClickHouseModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Default::default(),
    )
    .unwrap();
    let rows = app.catalog().unwrap();
    assert!(!rows.is_empty());
    let mut previous = None;
    for row in &rows {
        let (version, channel) = row.version.rsplit_once('-').unwrap();
        assert!(matches!(channel, "lts" | "stable"));
        let parts = flyenv_platform::discovery::version_components(version).unwrap();
        assert_eq!(parts.len(), 4);
        assert!(previous.is_none_or(|last| last >= parts));
        previous = Some(parts);
        let asset = if cfg!(target_arch = "aarch64") {
            "clickhouse-macos-aarch64"
        } else {
            "clickhouse-macos"
        };
        assert_eq!(
            row.url,
            format!(
                "https://github.com/ClickHouse/ClickHouse/releases/download/v{}/{asset}",
                row.version
            )
        );
        assert!(!row.managed && !row.installed);
    }
    println!(
        "{} releases {} through {}",
        rows.len(),
        rows[0].version,
        rows.last().unwrap().version
    );
    let cached = app.catalog().unwrap();
    assert!(
        rows.iter()
            .map(|r| &r.version)
            .eq(cached.iter().map(|r| &r.version))
    );
}
