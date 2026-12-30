//! The MCP adapter has its own version choice and takes no renderer extra arguments.
use super::*;
use crate::AppContext;
use flyenv_core::download::github_release::CACHE;
use std::{env, fs, net::TcpListener};

#[test]
#[ignore = "Requires FLYENV_TEST_MEILI_NEW and FLYENV_TEST_MEILI_OLD, two local Meilisearch releases"]
fn meili_start_uses_the_requested_executable_and_fork_default_without_moving_the_ui() -> Result<()>
{
    let temp = tempfile::tempdir()?;
    let base = temp.path().canonicalize()?;
    let root = base.join("profile");
    fs::create_dir(&root)?;
    let app = AppContext::open(root.clone())?;
    let new = PathBuf::from(env::var_os("FLYENV_TEST_MEILI_NEW").unwrap()).canonicalize()?;
    let old = PathBuf::from(env::var_os("FLYENV_TEST_MEILI_OLD").unwrap()).canonicalize()?;
    let dirs = vec![new.parent().unwrap(), old.parent().unwrap()];
    let scan: Value =
        serde_json::from_str(&app.request("meilisearch.scan", &json!({"dirs":dirs}).to_string())?)
            .unwrap();
    let version = scan
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["bin"] == json!(old))
        .unwrap()["version"]
        .as_str()
        .unwrap();
    let minor = version.rsplit_once('.').unwrap().0;
    app.request(
        "meilisearchPreferences.save",
        &json!({"dirs":dirs,"selected":new,"notes":{}}).to_string(),
    )?;
    let custom = base.join("desktop choice");
    fs::create_dir(&custom)?;
    app.picked_service_data_directory("meilisearch", &old, &custom)?;
    let port = TcpListener::bind(("127.0.0.1", 0))?.local_addr()?.port();
    let module = app.modules.get("meilisearch")?;
    let config = module.config().unwrap();
    let file = config.read()?;
    config.save(
        &format!("http_addr = \"127.0.0.1:{port}\"\nno_analytics = true\n"),
        &file.revision,
    )?;
    let allowed = old.clone();
    let tools = Services::new(
        root.clone(),
        Arc::new(move |bin, start| {
            assert_eq!(bin, allowed);
            start()
        }),
    );
    let run = |name: &str, version: &str| {
        tools.invoke(
            &app.modules,
            name,
            &json!({"flag":"meilisearch","version":version}),
            false,
        )
    };
    assert!(run("start_service", "0.0.0").is_err());
    assert_eq!(run("start_service", version)?, "meilisearch started");
    let service = module.service().unwrap();
    let first = service.status()?;
    assert_eq!(first.bin.as_ref(), Some(&old));
    let logs = run("list_log_files", "")?;
    assert!(
        logs.as_array()
            .unwrap()
            .iter()
            .all(|v| v["path"].as_str().unwrap().contains(version))
    );
    assert_eq!(logs.as_array().unwrap().len(), 2);
    assert_eq!(
        module.preferences().unwrap().get_preferences()?.selected,
        new.to_string_lossy()
    );
    assert!(
        !custom.join("data.ms").exists(),
        "MCPTools passes no working-directory override"
    );
    assert!(
        root.join("meilisearch")
            .join(minor)
            .join("data.ms/VERSION")
            .is_file()
    );
    assert_eq!(run("restart_service", version)?, "meilisearch restarted");
    assert_ne!(first.pid, service.status()?.pid);
    run("stop_service", version)?;
    assert_eq!(service.status()?.state, Phase::Stopped);
    assert_eq!(app.service_data_directory("meilisearch", &old)?, custom);
    assert!(TcpListener::bind(("127.0.0.1", port)).is_ok());
    Ok(())
}

#[test]
#[ignore = "Four official macOS arm64 assets in FLYENV_SEARCH_FIXTURES"]
#[cfg(target_arch = "aarch64")]
fn search_catalog_install_and_file_projections() -> Result<()> {
    let fixtures = PathBuf::from(env::var_os("FLYENV_SEARCH_FIXTURES").unwrap());
    for (flag, version, file, exe, configs, logs) in [
        (
            "elasticsearch",
            "8.19.27",
            "elasticsearch-8.19.27-darwin-aarch64.tar.gz",
            "bin/elasticsearch",
            3,
            4,
        ),
        (
            "meilisearch",
            "1.24.0",
            "meilisearch-1.24.0",
            "meilisearch",
            2,
            2,
        ),
        (
            "typesense",
            "30.2",
            "typesense-server-30.2-darwin-arm64.tar.gz",
            "typesense-server",
            2,
            1,
        ),
        (
            "zincsearch",
            "0.4.10",
            "zincsearch_0.4.10_darwin_arm64.tar.gz",
            "zincsearch",
            2,
            2,
        ),
    ] {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let owner = root.join(flag);
        let cache = owner.join("cache");
        fs::create_dir_all(&cache)?;
        fs::write(owner.join("initialized"), "")?;
        fs::write(cache.join(CACHE), json!([version]).to_string())?;
        let ext = if flag == "meilisearch" { "" } else { ".tar.gz" };
        fs::copy(
            fixtures.join(file),
            cache.join(format!("{flag}-{version}{ext}")),
        )?;
        let app = AppContext::open(root.clone())?;
        let tools = Services::new(
            root,
            Arc::new(|_, _| panic!("listing or installing must never start the service")),
        );
        let run = |name: &str, v: &str| {
            tools.invoke(&app.modules, name, &json!({"flag":flag,"version":v}), false)
        };
        assert!(run("install_service", "0.0.0").is_err());
        assert!(run("list_config_files", "../untrusted").is_err());
        let pre = run("list_online_versions", "")?;
        assert_eq!(pre[0]["version"], version);
        assert_eq!(pre[0]["installed"], false);
        let result = run("install_service", version)?;
        assert_eq!(result["installed"], version);
        let binary = owner
            .join("packages")
            .join(format!("{flag}-{version}"))
            .join(exe);
        let id = flyenv_platform::version_cache::Fingerprint::read(&binary)?;
        assert_eq!(run("install_service", version)?["installed"], version);
        assert!(flyenv_platform::version_cache::Fingerprint::read(&binary)? == id);
        assert_eq!(run("list_online_versions", "")?[0]["installed"], true);
        let status = run("service_status", "")?;
        assert!(status["installed"].as_u64().unwrap() >= 1);
        for (route, count) in [("list_config_files", configs), ("list_log_files", logs)] {
            let values = run(route, version)?;
            let files = values.as_array().unwrap();
            assert_eq!(files.len(), count, "{flag} {route}: {files:?}");
            for file in files {
                let path = Path::new(file["path"].as_str().unwrap());
                assert!(path.starts_with(&owner), "{flag}: {path:?}");
                assert_eq!(file["exists"], path.exists());
                assert!(file["name"].is_string());
                assert_eq!(file.as_object().unwrap().len(), 3);
            }
        }
        println!(
            "MCP {flag} {version}, install retry, unchanged binary, {configs} configs, {logs} logs"
        );
    }
    Ok(())
}

fn prepare_search_binary(flag: &str, workspace: &Path, source: &Path) -> Result<PathBuf> {
    use std::process::Command;
    let directory = workspace.join("0");
    let owner = workspace.join("profile").join(flag);
    fs::create_dir_all(&owner)?;
    fs::write(owner.join("initialized"), "")?;
    let binary = if flag == "elasticsearch" {
        // Use a clone with its own file realm and loopback TLS ports. The
        // helper's output includes ephemeral credentials and stays private.
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/parity/elasticsearch-auth-fixture.py");
        let distribution = source.ancestors().nth(2).ok_or_else(|| {
            Error::new("fixture", "Expected a distribution with bin/elasticsearch")
        })?;
        let output = Command::new("python3")
            .arg("-B")
            .arg(fixture)
            .arg("prepare")
            .arg(distribution)
            .arg(workspace)
            .output()?;
        assert!(
            output.status.success(),
            "preparing a private Elasticsearch distribution"
        );
        directory.join("bin/elasticsearch")
    } else {
        fs::create_dir(&directory)?;
        let name = source
            .file_name()
            .ok_or_else(|| Error::new("fixture", "Expected a service executable"))?;
        let bin = directory.join(name);
        fs::copy(source, &bin)?;
        let socket = TcpListener::bind(("127.0.0.1", 0))?;
        let port = socket.local_addr()?.port();
        let secret = uuid::Uuid::new_v4().simple();
        if flag == "typesense" {
            let peer = TcpListener::bind(("127.0.0.1", 0))?.local_addr()?.port();
            fs::write(
                owner.join("typesense-server.ini"),
                format!(
                    "[server]\napi-key = {secret}\ndata-dir = data\napi-port = {port}\npeering-port = {peer}\nthread-pool-size = 2\n"
                ),
            )?;
        } else {
            let data = owner.join("data");
            fs::write(
                owner.join("zincsearch.env"),
                format!(
                    "ZINC_FIRST_ADMIN_USER=admin\nZINC_FIRST_ADMIN_PASSWORD={secret}\nZINC_SERVER_ADDRESS=127.0.0.1\nZINC_SERVER_PORT={port}\nZINC_DATA_PATH={}\nZINC_TELEMETRY=false\nZINC_SENTRY=false\nZINC_PROFILER=false\n",
                    data.display()
                ),
            )?;
        }
        bin
    };
    Ok(binary)
}

#[test]
#[ignore = "Local macOS Elasticsearch, Typesense, and ZincSearch binaries in FLYENV_TEST_*"]
fn search_service_tools_control_only_the_requested_installation() -> Result<()> {
    for (flag, variable) in [
        ("typesense", "FLYENV_TEST_TYPESENSE_BINS"),
        ("zincsearch", "FLYENV_TEST_ZINCSEARCH_BIN"),
        ("elasticsearch", "FLYENV_TEST_ELASTICSEARCH_BINS"),
    ] {
        let source = env::split_paths(&env::var_os(variable).expect(variable))
            .next()
            .unwrap()
            .canonicalize()?;
        let temp = tempfile::tempdir()?;
        let workspace = temp.path().canonicalize()?;
        let profile = workspace.join("profile");
        let directory = workspace.join("0");
        let binary = prepare_search_binary(flag, &workspace, &source)?;
        let app = AppContext::open(profile.clone())?;
        let rows: Value = serde_json::from_str(&app.request(
            &format!("{flag}.scan"),
            &json!({"dirs":[directory]}).to_string(),
        )?)
        .unwrap();
        let version = rows
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["bin"] == json!(binary))
            .expect("test executable was discovered")["version"]
            .as_str()
            .unwrap();
        app.request(
            &format!("{flag}Preferences.save"),
            &json!({"dirs":[directory],"selected":binary,"notes":{}}).to_string(),
        )?;
        let allowed = binary.clone();
        let tools = Services::new(
            profile,
            Arc::new(move |bin, start| {
                assert_eq!(bin, allowed);
                start()
            }),
        );
        let run = |name: &str, requested: &str| {
            tools.invoke(
                &app.modules,
                name,
                &json!({"flag":flag,"version":requested}),
                false,
            )
        };
        let module = app.modules.get(flag)?;
        let service = module.service().unwrap();
        assert!(run("start_service", "0.0.0").is_err());
        assert!(service.status()?.pid.is_none());
        assert_eq!(run("start_service", version)?, format!("{flag} started"));
        let first = service.status()?;
        assert_eq!(first.bin.as_ref(), Some(&binary));
        assert!(first.pid.is_some());
        assert_eq!(
            run("service_status", "")?["runningVersions"],
            json!([version])
        );
        assert!(run("stop_service", "0.0.0").is_err());
        assert_eq!(service.status()?.pid, first.pid);
        assert_eq!(
            run("restart_service", version)?,
            format!("{flag} restarted")
        );
        let second = service.status()?;
        assert_eq!(second.bin.as_ref(), Some(&binary));
        assert!(second.pid.is_some() && second.pid != first.pid);
        assert_eq!(
            run("service_status", "")?["runningVersions"],
            json!([version])
        );
        run("stop_service", "")?;
        assert_eq!(service.status()?.state, Phase::Stopped);
        assert_eq!(run("service_status", "")?["running"], false);
        println!(
            "MCP {flag} {version} started {:?}, restarted {:?}, stopped",
            first.pid, second.pid
        );
    }
    Ok(())
}
