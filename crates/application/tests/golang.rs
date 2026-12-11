#![cfg(unix)]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{fs, os::unix::fs::PermissionsExt};

fn api(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}

#[test]
fn go_discovery_requires_companion_and_probes_with_the_runtime_environment() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let dirs = root.join("toolchains");
    for (folder, companion, script) in [
        (
            "Go 'kit'",
            true,
            r#"test "$1" = version && test "$GOROOT" = "${0%/bin/go}" && test "$GOTOOLCHAIN" = local && echo 'go version go1.27rc2 darwin/arm64'"#,
        ),
        (
            "missing formatter",
            false,
            "echo 'go version go1.28rc1 darwin/arm64'",
        ),
        ("invalid report", true, "echo 'found version go1.29.0'"),
    ] {
        let bin = dirs.join(folder).join("bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join("go"), format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(bin.join("go"), fs::Permissions::from_mode(0o755)).unwrap();
        if companion {
            fs::write(bin.join("gofmt"), "#!/bin/sh\nexit 0\n").unwrap();
            fs::set_permissions(bin.join("gofmt"), fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    let valid = dirs.join("Go 'kit'/bin/go");
    let missing = dirs.join("missing formatter/bin/go");
    let invalid = dirs.join("invalid report/bin/go");
    let app_home = root.join("app");
    let app = AppContext::open(app_home.clone()).unwrap();
    let list = api(
        &app,
        "application.installed",
        json!({"mode":"load","targets":[{"module":"golang","dirs":[dirs]}]}),
    );
    assert_eq!(list[0]["state"], "ready");
    let items = list[0]["items"].as_array().unwrap();
    assert_eq!(
        items.iter().find(|row| row["bin"] == json!(valid)).unwrap()["version"],
        "1.27rc2"
    );
    for path in [&missing, &invalid] {
        assert!(!items.iter().any(|row| row["bin"] == json!(path)));
        assert!(
            list[0]["issues"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["bin"] == json!(path))
        );
        assert!(
            app.request(
                "golangPreferences.save",
                &json!({"dirs":[dirs],"notes":{},"selected":path}).to_string()
            )
            .is_err()
        );
    }
    api(
        &app,
        "golangPreferences.save",
        json!({"dirs":[dirs],"notes":{},"selected":valid}),
    );
    drop(app);
    let reopened = AppContext::open(app_home).unwrap();
    assert_eq!(
        api(&reopened, "golangPreferences.get", json!({}))["selected"],
        json!(valid)
    );
}

#[test]
fn gvm_request_rejects_non_release_names_before_opening_a_terminal() {
    let temp = tempfile::tempdir().unwrap();
    let app = AppContext::open(temp.path().join("app")).unwrap();
    let error = app
        .request(
            "golang.ext.gvmOpen",
            &json!({"name":"go1.26.5rc1","action":"uninstall","confirmed":true,
                "cols":80,"rows":24,"resumeOnly":false})
            .to_string(),
        )
        .unwrap_err();
    assert!(
        error.message.contains("Select an official Go release"),
        "{error}"
    );
}

#[test]
#[ignore = "queries the actual official Go release metadata"]
fn gvm_catalog_uses_real_platform_binary_archives() {
    let temp = tempfile::tempdir().unwrap();
    let app = AppContext::open(temp.path().join("app")).unwrap();
    let versions = api(&app, "golang.ext.gvmReleases", json!({}));
    let versions = versions.as_array().unwrap();
    let index = |name| versions.iter().position(|row| row == name).unwrap();
    assert!(index("go1.26.5") < index("go1.26.2"));
    assert!(versions.contains(&json!("go1.25.0")));
    assert!(versions.iter().all(|name| {
        let name = name.as_str().unwrap().strip_prefix("go").unwrap();
        name.split('.').count() == 3 && name.bytes().all(|b| b.is_ascii_digit() || b == b'.')
    }));
}

#[test]
fn static_go_needs_a_catalog_selection_before_any_download() {
    let temp = tempfile::tempdir().unwrap();
    let app = AppContext::open(temp.path().join("app")).unwrap();
    let error = app
        .request("golang.download", r#"{"version":"../go1.26.5"}"#)
        .unwrap_err();
    assert!(
        error.message.contains("Refresh versions before installing"),
        "{error}"
    );
}

#[test]
#[ignore = "downloads an official macOS arm64 Go release and extracts it locally"]
fn static_go_downloads_verifies_reopens_and_removes_the_real_package() {
    if !cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        panic!("This publisher digest is pinned for macOS arm64");
    }
    use std::{
        process::Command,
        thread,
        time::{Duration, Instant},
    };
    let temp = tempfile::tempdir().unwrap();
    let app_home = temp.path().join("app");
    let app = AppContext::open(app_home.clone()).unwrap();
    let version = "1.26.5";
    let expected = "efb87ff28af9a188d0536ef5d42e63dd52ba8263cd7344a993cc48dd11dedb6a";
    let packages = app_home.join("golang/packages");
    let destination = packages.join(format!("go-{version}"));
    let bin = destination.join("bin/go");
    let request = json!({"version":version});
    let row = || {
        let catalog = api(&app, "golang.catalog", json!({}));
        catalog
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["version"] == version)
            .unwrap()
            .clone()
    };
    let wait = |predicate: &dyn Fn(&Value) -> bool| {
        let deadline = Instant::now() + Duration::from_secs(360);
        loop {
            let status = api(&app, "golang.downloadStatus", json!({}));
            if predicate(&status) {
                return status;
            }
            assert!(
                status["state"] != "error" && Instant::now() < deadline,
                "{status}"
            );
            thread::sleep(Duration::from_millis(35));
        }
    };
    assert_eq!(row()["installed"], false);
    assert_eq!(
        api(&app, "golang.download", request.clone())["state"],
        "downloading"
    );
    wait(&|s| s["state"] == "downloading" && s["bytes"].as_u64().unwrap_or_default() > 0);
    assert!(
        app.request(
            "golang.uninstall",
            &json!({"version":version,"confirmed":true}).to_string()
        )
        .unwrap_err()
        .message
        .contains("Wait for the current download")
    );
    api(&app, "golang.cancel", json!({}));
    wait(&|s| s["state"] == "cancelled");
    assert!(!destination.exists());
    assert!(
        fs::read_dir(&packages)
            .unwrap()
            .all(|entry| { entry.unwrap().file_name() == ".flyenv-catalog.json" })
    );
    api(&app, "golang.download", request.clone());
    let complete = wait(&|s| s["state"] == "installed");
    assert_eq!(complete["sha256"], expected);
    let output = Command::new(&bin)
        .args(["tool", "compile", "-V"])
        .env("GOROOT", &destination)
        .env("GOTOOLCHAIN", "local")
        .output()
        .unwrap();
    assert!(
        output.status.success()
            && String::from_utf8_lossy(&output.stdout).contains("compile version go1.26.5")
    );
    let receipt: Value =
        serde_json::from_slice(&fs::read(destination.join(".flyenv-install.json")).unwrap())
            .unwrap();
    assert_eq!(receipt["sha256"], expected);
    assert_eq!(row()["managed"], true);
    drop(app);
    let reopened = AppContext::open(app_home).unwrap();
    let rows = api(&reopened, "golang.scan", json!({"dirs":[]}));
    assert!(
        rows.as_array()
            .unwrap()
            .iter()
            .any(|r| r["version"] == version && r["bin"] == json!(bin.canonicalize().unwrap()))
    );
    assert!(
        reopened
            .request(
                "golang.uninstall",
                &json!({"version":version,"confirmed":false}).to_string()
            )
            .is_err()
    );
    assert!(bin.exists());
    api(
        &reopened,
        "golang.uninstall",
        json!({"version":version,"confirmed":true}),
    );
    assert!(!destination.exists());
}
