//! Invoke registered module routes without any install, update or mutation operation.
use flyenv_application::AppContext;
#[cfg(target_os = "macos")]
use serde_json::{Value, json};

#[test]
fn package_catalog_demands_a_registered_module_and_a_supported_source() {
    let tmp = tempfile::tempdir().unwrap();
    let app = AppContext::open(tmp.path().into()).unwrap();
    assert!(
        app.request("nginx.status", r#"{"source":"legacy-client"}"#)
            .is_ok()
    );
    for body in [r#"{}"#, r#"{"source":"shell"}"#] {
        assert_eq!(
            app.request("nginx.packageCatalog", body).unwrap_err().code,
            "argument"
        );
    }
    assert_eq!(
        app.request("unknown.packageCatalog", r#"{"source":"brew"}"#)
            .unwrap_err()
            .code,
        "unknown_module"
    );
}

#[cfg(target_os = "macos")]
#[test]
fn failed_brew_probe_preserves_manual_diagnostic_and_other_source() {
    use std::{env, fs, os::unix::fs::PermissionsExt, process::Command};
    const CHILD: &str = "FLYENV_TEST_CATALOG_FALLBACK";
    let Some(root) = env::var_os(CHILD) else {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        fs::create_dir(root.join("fixture bin")).unwrap();
        // Hide real managers, including the standard Finder paths. Only the
        // private fixtures can be probed. Never download, authorize or install.
        let policy = format!(
            r#"(version 1)(allow default)
            (deny network-outbound (remote ip "*:*"))
            (deny file-read* process-exec (regex #"/(brew|port|nanobrew|nb)$"))
            (allow file-read* process-exec (subpath {}))
            (deny process-exec (regex #"/(sudo|su|osascript|curl|wget|installer|softwareupdate)$"))"#,
            json!(root)
        );
        let status = Command::new("/usr/bin/sandbox-exec")
            .arg("-p")
            .arg(policy)
            .arg(env::current_exe().unwrap())
            .args([
                "--exact",
                "failed_brew_probe_preserves_manual_diagnostic_and_other_source",
            ])
            .env_clear()
            .env("PATH", root.join("fixture bin"))
            .env("HOME", &root)
            .env("TMPDIR", &root)
            .env("FLYENV_DATA_ROOT", root.join("legacy"))
            .env(CHILD, &root)
            .status()
            .unwrap();
        assert!(status.success());
        return;
    };
    let root = std::path::PathBuf::from(root);
    let tools = root.join("fixture bin");
    assert_eq!(env::var_os("PATH").unwrap(), tools.as_os_str());
    let fixture = |name: &str, script: &str| {
        let path = tools.join(name);
        let file = tempfile::NamedTempFile::new_in(&tools).unwrap();
        fs::write(file.path(), format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(file.path(), fs::Permissions::from_mode(0o700)).unwrap();
        file.persist(path).unwrap();
    };
    fixture(
        "port",
        r#"case "$1" in
version) echo 'Version: 2.10.7';;
search) printf 'nginx\t1.28.0\twww\tHigh-performance HTTP(S) server\nnginx12\t1.2\twww\tHigh-performance HTTP(S) server\nnginx34\t3.4\twww\tUnrelated utility\n';;
installed) echo called > "$HOME/port-installed"; echo 'None of the specified ports are installed.';;
*) exit 74;;
esac"#,
    );
    let app = AppContext::open(root.join("data")).unwrap();
    // A sliced request belongs to a tapped Brew catalog. Reject it before
    // probing the environment, even when the module normally returns no rows.
    for part in ["tap", "formulae"] {
        for (module, source) in [
            ("dotnet", "port"),
            ("erlang", "brew"),
            ("typesense", "port"),
            ("consul", "port"),
            ("rnacos", "brew"),
            ("etcd", "brew"),
        ] {
            let body = json!({"source": source, "part": part});
            assert_eq!(
                app.request(&format!("{module}.packageCatalog"), &body.to_string())
                    .unwrap_err()
                    .code,
                "unsupported_capability",
                "{module} {body}"
            );
        }
    }
    for part in ["tap", "formulae"] {
        let body = json!({"source":"brew", "part":part});
        assert_eq!(
            app.request("consul.packageCatalog", &body.to_string())
                .unwrap_err()
                .code,
            "managerMissing"
        );
    }
    let legacy: Value = serde_json::from_str(
        &app.request("dotnet.packageCatalog", r#"{"source":"port"}"#)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(legacy, json!({"rows": [], "warnings": []}));
    assert_eq!(
        app.request("nginx.packageCatalog", r#"{"source":"brew"}"#)
            .unwrap_err()
            .code,
        "managerMissing"
    );
    let setup = setup_admission(&app);
    fixture("brew", "echo 'Broken Homebrew' >&2; exit 73");
    assert_eq!(
        app.request("nginx.brewSetup", &setup.to_string())
            .unwrap_err()
            .code,
        "catalogChanged"
    );
    let managers: Value =
        serde_json::from_str(&app.request("nginx.packageManagers", "{}").unwrap()).unwrap();
    assert_eq!(managers, json!({"brew": false, "port": true}));
    let error = app
        .request("nginx.packageCatalog", r#"{"source":"brew"}"#)
        .unwrap_err();
    assert_eq!(error.code, "brewUnavailable");
    assert!(
        error
            .message
            .starts_with(tools.join("brew").to_str().unwrap())
    );
    assert!(error.to_string().contains("Broken Homebrew"));
    let port: Value = serde_json::from_str(
        &app.request("nginx.packageCatalog", r#"{"source":"port"}"#)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(port["rows"][0]["version"], "1.28.0");
    let rows = port["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1]["name"], "nginx12");
    assert!(!root.join("port-installed").exists());
    for row in rows {
        let binary = std::path::Path::new("/opt/local/sbin").join(row["name"].as_str().unwrap());
        assert_eq!(row["installationKnown"], true);
        assert_eq!(
            !row["installed"].as_array().unwrap().is_empty(),
            binary.exists()
        );
    }

    // A new executable must invalidate the failed probe in this same app.
    // A working Cellar alone suffices even if the repository cannot be read.
    fixture(
        "brew",
        r#"case "$*" in
--cellar) echo "$HOME/Cellar";;
--prefix) echo "$HOME";;
"info --json --formula nginx") echo '[{"full_name":"nginx","versions":{"stable":"1.28.1"},"installed":[]}]';;
*) exit 75;;
esac"#,
    );
    let catalog: Value = serde_json::from_str(
        &app.request("nginx.packageCatalog", r#"{"source":"brew"}"#)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(catalog["program"]["path"], json!(tools.join("brew")));
    assert_eq!(catalog["rows"][0]["version"], "1.28.1");
    let managers: Value =
        serde_json::from_str(&app.request("nginx.packageManagers", "{}").unwrap()).unwrap();
    assert_eq!(managers, json!({"brew":true, "port":true}));
    fs::remove_file(tools.join("brew")).unwrap();
    assert_eq!(
        app.request("nginx.packageCatalog", r#"{"source":"brew"}"#)
            .unwrap_err()
            .code,
        "managerMissing"
    );
}

#[cfg(target_os = "macos")]
fn setup_admission(app: &AppContext) -> Value {
    let call = |route: &str, body: &Value| {
        app.request(route, &body.to_string())
            .map(|v| serde_json::from_str::<Value>(&v).unwrap())
    };
    let mut setup = json!({"session":{"key":"test-setup","confirmed":false,"resumeOnly":false,"cols":80,"rows":24},"chinese":false});
    let route = "nginx.brewSetup";
    assert_eq!(
        call("unknown.brewSetup", &setup).unwrap_err().code,
        "unknown_module"
    );
    assert_eq!(call(route, &json!({})).unwrap_err().code, "argument");
    assert_eq!(
        call(route, &setup).unwrap_err().message,
        "terminal.confirmation_required"
    );
    setup["session"]["confirmed"] = json!(true);
    for field in ["command", "path", "script"] {
        let mut custom = setup.clone();
        custom[field] = json!("/arbitrary");
        assert_eq!(call(route, &custom).unwrap_err().code, "argument");
    }
    let mut resume = setup.clone();
    resume["session"]["resumeOnly"] = json!(true);
    resume["session"]["confirmed"] = json!(false);
    assert_eq!(
        call(route, &resume).unwrap_err().message,
        "terminal.session_missing"
    );
    let id = call(route, &setup).unwrap()["id"].clone();
    assert_eq!(call(route, &resume).unwrap()["id"], id);
    assert_eq!(call(route, &setup).unwrap()["id"], id);
    assert_eq!(
        call("redis.brewSetup", &setup).unwrap_err().message,
        "terminal.brew_busy"
    );
    // Cancel the private PTY at the first prompt without sending any input.
    call("terminal.close", &json!({"id":id})).unwrap();
    assert_eq!(
        call(route, &resume).unwrap_err().message,
        "terminal.session_missing"
    );
    setup
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires working Homebrew and MacPorts indexes, FLYENV_ARCH_REDIS=1"]
fn real_registered_sources_report_versions_without_changing_selections() {
    let tmp = tempfile::tempdir().unwrap();
    let app = AppContext::open(tmp.path().into()).unwrap();
    for module in ["nginx", "redis"] {
        let call = |op: &str, args: Value| -> Value {
            let reply = app
                .request(&format!("{module}.{op}"), &args.to_string())
                .unwrap();
            serde_json::from_str(&reply).unwrap()
        };
        assert_eq!(
            call("packageManagers", json!({})),
            json!({"brew":true,"port":true})
        );
        let initial = call("status", json!({}));
        for source in ["brew", "port"] {
            let result = call("packageCatalog", json!({"source":source}));
            let rows = result["rows"].as_array().unwrap();
            let base = rows.iter().find(|r| r["name"] == module).unwrap();
            assert!(base["version"].as_str().is_some_and(|v| !v.is_empty()));
            assert_eq!(base["installationKnown"], true);
            eprintln!(
                "{module}/{source} {} {}",
                result["rows"], result["warnings"]
            );
        }
        assert_eq!(call("status", json!({})), initial);
    }
    app.shutdown().unwrap();
}
