#![cfg(all(target_os = "macos", target_arch = "aarch64"))]

use flyenv_core::{
    download::{github_release, managed_zip::RECEIPT},
    web_panel::{owned_connection_at, require_ipv4_listener},
};
use flyenv_module_api::{
    download::TransferState,
    module::{
        ConfigProvider, InstallationProvider, ServiceProvider, SoftwareModule, VersionProvider,
    },
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{Phase, ServiceAction, ServiceStatus},
};
use flyenv_platform::{
    command::command_output,
    discovery_env::DiscoveryEnvironment,
    process::process_arguments,
    version_cache::{Fingerprint, VersionCache},
};
use flyenv_shared::{Error, Result};
use flyenv_zincsearch::ZincSearchModule;
use std::{
    env, fs,
    io::{Read, Write},
    net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

const STABLE: &str = "0.4.10";
const BETA: &str = "1.0.0-beta3";
const STABLE_SHA: &str = "4458201fc76b01647d04efb948ab6012e60a8687fda79263cb3c594ff9c1b01d";
const BETA_SHA: &str = "44436ad257a5d3f42323a02e2ea5f77e7242022d19b96ce45dea0a58b04865b2";
const USER: &str = "flyenv_live_auth_probe";
const CERT: &str = "fixture-missing-certificate.pem";
const KEY: &str = "fixture-missing-key.pem";
const INDEX: &str = "flyenv-live-switch";
const MARKER: &str = "flyenvswitchretained";
const DOCUMENT: &str = r#"{"fixture":"flyenvswitchretained"}"#;
const SEARCH: &str = r#"{"search_type":"match","query":{"term":"flyenvswitchretained","field":"fixture"},"from":0,"max_results":5,"_source":[]}"#;

#[test]
#[ignore = "Requires the 1.0.0-beta3 official macOS arm64 archive"]
fn browser_connections_do_not_block_reopening_a_stopped_service() -> Result<()> {
    let scratch = tempfile::tempdir()?;
    let root = scratch.path().canonicalize()?.join("keepalive");
    let beta = archive("FLYENV_TEST_ZINCSEARCH_BETA_ARCHIVE")?;
    let password = fixture_password(&root);
    let (app, packages) = install(&root, &[(BETA, &beta, BETA_SHA)])?;
    let bin = &packages[0];
    let port = private_port()?;
    let endpoint = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    set_config(
        &app,
        &root.join("index"),
        port,
        "127.0.0.1",
        &password,
        None,
    )?;
    let launched = Instant::now();
    let pid = running(&app.control(ServiceAction::Start, Some(bin))?, bin, port)?;
    assert!(
        launched.elapsed() >= Duration::from_secs(2),
        "reported running before the two-second startup window elapsed"
    );
    // The browser can keep its half of the connection after reading EOF.
    let client = TcpStream::connect(endpoint)?;
    read_http_health(client.try_clone()?, endpoint)?;
    stop(&app, port, pid)?;
    require_tcp_state(port, "FIN_WAIT_2")?;
    let new_pid = running(&app.control(ServiceAction::Start, Some(bin))?, bin, port)?;
    assert_ne!(pid, new_pid);
    request(port, &password, "/healthz", None)?;
    stop(&app, port, new_pid)?;
    let unrelated = TcpListener::bind(endpoint)?;
    let collision = app.control(ServiceAction::Start, Some(bin)).unwrap_err();
    assert_eq!(collision.code, "listen");
    assert_eq!(unrelated.local_addr()?, endpoint);
    drop(client);
    println!(
        "HTTP FIN_WAIT_2 port {port}, stopped PID {pid}, reopened PID {new_pid}, unrelated listener protected"
    );
    Ok(())
}

#[test]
#[ignore = "Requires the 0.4.10 official macOS arm64 archive"]
fn preserves_the_current_listener_if_a_restart_cannot_bind() -> Result<()> {
    let scratch = tempfile::tempdir()?;
    let root = scratch.path().canonicalize()?;
    let stable = archive("FLYENV_TEST_ZINCSEARCH_STABLE_ARCHIVE")?;
    let password = fixture_password(&root);
    let bind_root = root.join("bind");
    let (app, packages) = install(&bind_root, &[(STABLE, &stable, STABLE_SHA)])?;
    let old = &packages[0];
    let port = private_port()?;
    let data = bind_root.join("index");
    set_config(&app, &data, port, "127.0.0.1", &password, None)?;
    let first_pid = running(&app.control(ServiceAction::Start, Some(old))?, old, port)?;
    let web = || {
        app.operations()
            .into_iter()
            .find(|op| op.name == "webUrl")
            .unwrap()
            .invoke("{}")
    };
    assert_eq!(web()?, format!("\"http://127.0.0.1:{port}/\""));
    let unrelated = TcpListener::bind((Ipv6Addr::LOCALHOST, port))?;
    for host in ["::1", "::"] {
        set_config(&app, &data, port, host, &password, None)?;
        assert_eq!(
            web()?,
            "null",
            "edited endpoint must not target another listener"
        );
        let refused = app.control(ServiceAction::Restart, Some(old)).unwrap_err();
        assert_eq!(refused.code, "listen");
        assert!(refused.message.contains(&format!("[{host}]:{port}")));
        assert_eq!(running(&app.status()?, old, port)?, first_pid);
        request(port, &password, "/healthz", None)?;
        println!(
            "[{host}]:{port} collision rejected; original PID {first_pid} still serves HTTP on 127.0.0.1:{port}"
        );
    }
    set_config(&app, &data, port, "127.0.0.1", &password, None)?;
    let second_pid = running(&app.control(ServiceAction::Restart, Some(old))?, old, port)?;
    assert_ne!(second_pid, first_pid);
    request(port, &password, "/healthz", None)?;
    println!(
        "Same-address IPv4 restart succeeded with PID {second_pid} while the unrelated IPv6 listener stayed active"
    );
    drop(unrelated);

    close_health_connection(port)?;
    stop(&app, port, second_pid)?;
    require_tcp_state(port, "TIME_WAIT")?;
    let reopened_pid = running(&app.control(ServiceAction::Start, Some(old))?, old, port)?;
    assert_ne!(reopened_pid, second_pid);
    request(port, &password, "/healthz", None)?;
    println!(
        "Confirmed old HTTP TIME_WAIT; immediate same-port reopen succeeded with PID {reopened_pid} on 127.0.0.1:{port}"
    );
    set_config(&app, &data, port, "::", &password, None)?;
    let expanded = app.control(ServiceAction::Restart, Some(old))?;
    assert_eq!(expanded.state, Phase::Running);
    let expanded_pid = expanded.pid.expect("dual-stack service has a PID");
    assert_ne!(expanded_pid, reopened_pid);
    for endpoint in [
        SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
        SocketAddr::from((Ipv6Addr::LOCALHOST, port)),
    ] {
        read_http_health(owned_connection_at(expanded_pid, endpoint)?, endpoint)?;
    }
    stop(&app, port, expanded_pid)?;
    println!("Same-port IPv4 to dual-stack switch now serves health over both families");

    let port = TcpListener::bind((Ipv6Addr::LOCALHOST, 0))?
        .local_addr()?
        .port();
    let ipv6 = SocketAddr::from((Ipv6Addr::LOCALHOST, port));
    set_config(&app, &data, port, "::1", &password, None)?;
    let before = app.control(ServiceAction::Start, Some(old))?;
    assert_eq!(before.state, Phase::Running);
    let ipv6_pid = before.pid.expect("the IPv6 service has a PID");
    let unrelated_ipv4 = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
    set_config(&app, &data, port, "::", &password, None)?;
    let refused = app.control(ServiceAction::Restart, Some(old)).unwrap_err();
    assert_eq!(refused.code, "listen");
    assert!(refused.message.contains(&format!("[::]:{port}")));
    let after = app.status()?;
    assert_eq!(after.state, Phase::Running);
    assert_eq!(after.pid, Some(ipv6_pid));
    assert_eq!(process_arguments(ipv6_pid)?.0, old.as_os_str());
    read_http_health(owned_connection_at(ipv6_pid, ipv6)?, ipv6)?;
    println!(
        "[::]:{port} rejected an unrelated IPv4 listener; original IPv6 PID {ipv6_pid} still serves HTTP"
    );
    drop(unrelated_ipv4);
    stop(&app, port, ipv6_pid)?;
    assert!(TcpStream::connect(ipv6).is_err());
    Ok(())
}

#[test]
#[ignore = "Requires two official macOS arm64 archives"]
fn limits_recovery_after_a_failed_release_switch() -> Result<()> {
    let scratch = tempfile::tempdir()?;
    let root = scratch.path().canonicalize()?;
    let stable = archive("FLYENV_TEST_ZINCSEARCH_STABLE_ARCHIVE")?;
    let beta = archive("FLYENV_TEST_ZINCSEARCH_BETA_ARCHIVE")?;
    let password = fixture_password(&root);
    let switch_root = root.join("switch");
    let (app, packages) = install(
        &switch_root,
        &[(STABLE, &stable, STABLE_SHA), (BETA, &beta, BETA_SHA)],
    )?;
    let [old, candidate] = packages.as_slice() else {
        unreachable!("both managed releases were installed")
    };
    assert!(Fingerprint::read(old)? != Fingerprint::read(candidate)?);
    let port = private_port()?;
    let old_data = switch_root.join("old-index");
    let other_data = switch_root.join("new-index");
    set_config(&app, &old_data, port, "127.0.0.1", &password, None)?;
    let old_pid = running(&app.control(ServiceAction::Start, Some(old))?, old, port)?;
    request(
        port,
        &password,
        &format!("/api/{INDEX}/_doc"),
        Some(DOCUMENT),
    )?;
    request(
        port,
        &password,
        &format!("/api/index/{INDEX}/refresh"),
        Some(""),
    )?;
    let doc_id = document_id(port, &password)?;

    let error_log = switch_root.join(format!("zincsearch/zincsearch-{BETA}-start-error.log"));
    fs::write(&error_log, "unrelated fixture log from an earlier launch\n")?;
    let independent_tls = switch_root.join("independent-attempt");
    set_config(
        &app,
        &other_data,
        port,
        "127.0.0.1",
        &password,
        Some(&independent_tls),
    )?;
    let failed = app
        .control(ServiceAction::Start, Some(candidate))
        .unwrap_err();
    assert_real_tls_failure(&failed, &independent_tls.join(CERT), &password);
    assert!(failed.message.contains("Restored prior ZincSearch"));
    let recovered_pid = running(&app.status()?, old, port)?;
    assert_ne!(recovered_pid, old_pid);
    assert!(process_arguments(old_pid).is_err());
    assert_eq!(document_id(port, &password)?, doc_id);
    assert!(other_data.is_dir());
    println!(
        "Independent index: actual beta3 TLS failure restored 0.4.10 PID {recovered_pid}; document still readable"
    );

    let shared_tls = switch_root.join("shared-attempt");
    set_config(
        &app,
        &old_data,
        port,
        "127.0.0.1",
        &password,
        Some(&shared_tls),
    )?;
    let failed = app
        .control(ServiceAction::Start, Some(candidate))
        .unwrap_err();
    assert_real_tls_failure(&failed, &shared_tls.join(CERT), &password);
    assert!(!failed.message.contains(&*independent_tls.to_string_lossy()));
    assert!(!failed.message.contains("Restored prior ZincSearch"));
    let status = app.status()?;
    assert_eq!(status.state, Phase::Error);
    assert!(status.pid.is_none());
    assert!(process_arguments(recovered_pid).is_err());
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err());
    assert!(old_data.read_dir()?.next().is_some());
    assert!(fs::read_to_string(error_log)?.contains(CERT));
    assert_eq!(Path::new(&app.get_preferences()?.selected), old);
    println!(
        "Shared index: actual beta3 TLS failure left both releases stopped with the prior preference and files intact"
    );

    // Read the retained data from an explicit reopen, using a fresh loopback endpoint.
    let reopen_port = private_port()?;
    set_config(&app, &old_data, reopen_port, "127.0.0.1", &password, None)?;
    let reopened_pid = running(
        &app.control(ServiceAction::Start, Some(old))?,
        old,
        reopen_port,
    )?;
    assert_eq!(document_id(reopen_port, &password)?, doc_id);
    stop(&app, reopen_port, reopened_pid)?;
    println!(
        "Explicit private-fixture reopen retrieved the same document ID; all test listeners released"
    );
    Ok(())
}

fn archive(name: &str) -> Result<PathBuf> {
    let path = env::var_os(name).ok_or_else(|| Error::new("fixture", format!("Set {name}")))?;
    Ok(PathBuf::from(path).canonicalize()?)
}

fn fixture_password(root: &Path) -> String {
    format!("fixture-{}", root.file_name().unwrap().to_string_lossy())
}

fn install(
    root: &Path,
    releases: &[(&str, &Path, &str)],
) -> Result<(ZincSearchModule, Vec<PathBuf>)> {
    fs::create_dir(root)?;
    let app = ZincSearchModule::new(
        root,
        Arc::new(VersionCache::new(root.to_owned())),
        Arc::new(DiscoveryEnvironment::default()),
    )?;
    let cache = root.join("zincsearch/cache");
    fs::create_dir_all(&cache)?;
    fs::write(
        cache.join(github_release::CACHE),
        format!(r#"["{STABLE}","{BETA}"]"#),
    )?;
    app.catalog()?;
    let mut packages = Vec::new();
    for (version, archive, sha) in releases {
        let cached = cache.join(format!("zincsearch-{version}.tar.gz"));
        fs::copy(archive, &cached)?;
        // 3cca3746 removed the extra GitHub digest request and receipt field.
        // Verify the actual cached archive against the fixed upstream digest.
        let digest = command_output(
            Command::new("/usr/bin/shasum")
                .args(["-a", "256"])
                .arg(&cached),
            Duration::from_secs(15),
        )?;
        assert!(digest.status.success());
        assert_eq!(
            String::from_utf8_lossy(&digest.stdout)
                .split_whitespace()
                .next(),
            Some(*sha)
        );
        app.install(version)?;
        let deadline = Instant::now() + Duration::from_secs(90);
        loop {
            let progress = app.progress()?;
            match progress.state {
                TransferState::Installed => break,
                TransferState::Downloading
                | TransferState::Verifying
                | TransferState::Installing
                    if Instant::now() < deadline =>
                {
                    thread::sleep(Duration::from_millis(100))
                }
                _ => return Err(Error::new("download", format!("{version}: {progress:?}"))),
            }
        }
        let path = root.join(format!("zincsearch/packages/zincsearch-{version}"));
        let receipt = fs::read_to_string(path.join(RECEIPT))?;
        let expected = tempfile::tempdir()?;
        assert!(
            Command::new("/usr/bin/tar")
                .arg("-xf")
                .arg(&cached)
                .arg("-C")
                .arg(expected.path())
                .arg("zincsearch")
                .status()?
                .success()
        );
        assert!(
            Command::new("/usr/bin/cmp")
                .arg(expected.path().join("zincsearch"))
                .arg(path.join("zincsearch"))
                .status()?
                .success()
        );
        assert!(receipt.contains(&format!(
            "/v{version}/zincsearch_{version}_darwin_arm64.tar.gz"
        )));
        packages.push(path.join("zincsearch"));
        println!(
            "Official cached {version}: archive SHA-256, published executable and URL receipt match"
        );
    }
    let rows = app.scan(&[])?;
    for (package, (version, _, _)) in packages.iter().zip(releases) {
        assert!(
            rows.iter()
                .any(|row| row.bin == *package && row.version == *version)
        );
    }
    app.save_preferences(VersionPreferences {
        selected: packages[0].to_string_lossy().into_owned(),
        ..Default::default()
    })?;
    Ok((app, packages))
}

fn private_port() -> Result<u16> {
    Ok(TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?
        .local_addr()?
        .port())
}

fn set_config(
    app: &ZincSearchModule,
    data: &Path,
    port: u16,
    host: &str,
    password: &str,
    invalid_tls_in: Option<&Path>,
) -> Result<()> {
    let mut contents = format!(
        "ZINC_FIRST_ADMIN_USER={USER}\nZINC_FIRST_ADMIN_PASSWORD={password}\nZINC_DATA_PATH={}\nZINC_SERVER_ADDRESS={host}\nZINC_SERVER_PORT={port}\nZINC_TELEMETRY=false\nZINC_SENTRY=false\nZINC_PROFILER=false\nGIN_MODE=release\n",
        data.display(),
    );
    if let Some(root) = invalid_tls_in {
        let cert = root.join(CERT);
        let key = root.join(KEY);
        assert!(!cert.exists() && !key.exists());
        contents.push_str(&format!(
            "ZINC_SERVER_TLS_CERTIFICATE_FILE={}\nZINC_SERVER_TLS_KEY_FILE={}\n",
            cert.display(),
            key.display(),
        ));
    }
    let saved = app.save(&contents, &app.read()?.revision)?;
    assert_eq!(saved.text, contents);
    Ok(())
}

fn running(status: &ServiceStatus, bin: &Path, port: u16) -> Result<u32> {
    assert_eq!(status.state, Phase::Running, "{status:?}");
    assert_eq!(status.bin.as_deref(), Some(bin));
    let pid = status.pid.expect("the running service has a PID");
    assert_eq!(process_arguments(pid)?.0, bin.as_os_str());
    require_ipv4_listener(pid, port)?;
    Ok(pid)
}

fn stop(app: &ZincSearchModule, port: u16, pid: u32) -> Result<()> {
    assert_eq!(
        app.control(ServiceAction::Stop, None)?.state,
        Phase::Stopped
    );
    assert!(process_arguments(pid).is_err());
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err());
    Ok(())
}

fn close_health_connection(port: u16) -> Result<()> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    read_http_health(TcpStream::connect(address)?, address)
}

fn read_http_health(mut http: TcpStream, address: SocketAddr) -> Result<()> {
    http.set_read_timeout(Some(Duration::from_secs(3)))?;
    write!(
        http,
        "GET /healthz HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n"
    )?;
    let mut response = Vec::new();
    http.read_to_end(&mut response)?;
    assert!(response.starts_with(b"HTTP/1.1 200"));
    Ok(())
}

fn require_tcp_state(port: u16, state: &str) -> Result<()> {
    let local = format!("127.0.0.1.{port}");
    let mut netstat = Command::new("/usr/sbin/netstat");
    netstat.args(["-anv", "-p", "tcp"]);
    let output = command_output(&mut netstat, Duration::from_secs(5))?;
    assert!(output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stdout).lines().any(|line| {
            let columns: Vec<_> = line.split_whitespace().collect();
            columns.first() == Some(&"tcp4")
                && columns.get(3) == Some(&local.as_str())
                && columns.get(5) == Some(&state)
        }),
        "Expected a {state} socket on the stopped private HTTP listener"
    );
    Ok(())
}

fn request(port: u16, password: &str, path: &str, body: Option<&str>) -> Result<String> {
    let mut cmd = Command::new("/usr/bin/curl");
    cmd.env_clear().args([
        "-q",
        "--silent",
        "--show-error",
        "--fail",
        "--max-time",
        "5",
        "--noproxy",
        "*",
        "--user",
        &format!("{USER}:{password}"),
    ]);
    if let Some(body) = body {
        cmd.args(["--header", "Content-Type: application/json", "--data", body]);
    }
    cmd.arg(format!("http://127.0.0.1:{port}{path}"));
    let output = command_output(&mut cmd, Duration::from_secs(6))?;
    if !output.status.success() {
        return Err(Error::new(
            "http",
            format!("{path}: {}", String::from_utf8_lossy(&output.stderr)),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn document_id(port: u16, password: &str) -> Result<String> {
    let deadline = Instant::now() + Duration::from_secs(35);
    loop {
        let body = request(
            port,
            password,
            &format!("/api/{INDEX}/_search"),
            Some(SEARCH),
        )?;
        if body.contains(MARKER)
            && let Some((_, id)) = body.split_once(r#""_id""#)
            && let Some(id) = id.trim_start().strip_prefix(':')
            && let Some(id) = id.trim_start().strip_prefix('"')
            && let Some((id, _)) = id.split_once('"')
        {
            assert!(!id.is_empty());
            return Ok(id.into());
        }
        if Instant::now() >= deadline {
            return Err(Error::new(
                "test",
                format!("The stored fixture document was not found: {body}"),
            ));
        }
        thread::sleep(Duration::from_millis(100));
    }
}

fn assert_real_tls_failure(error: &Error, certificate: &Path, password: &str) {
    assert!(matches!(error.code, "start" | "ready"), "{error}");
    assert!(
        error.message.contains(&*certificate.to_string_lossy()),
        "{error}"
    );
    assert!(
        !error
            .message
            .contains("unrelated fixture log from an earlier launch")
    );
    assert!(!error.message.contains(password));
    assert!(!error.message.contains(USER));
}
