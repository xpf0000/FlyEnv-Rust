//! Production routes and PTYs, with isolated package manager executables.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant},
};

#[test]
fn apache_package_rows() {
    const CHILD: &str = "FLYENV_ISOLATED_APACHE_PACKAGES";
    let Some(prefix) = env::var_os(CHILD) else {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        fs::write(root.join("isolated-test"), "").unwrap();
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/server-catalog/manager.py");
        for name in ["brew", "port"] {
            fs::copy(&fixture, root.join(name)).unwrap();
            fs::set_permissions(root.join(name), fs::Permissions::from_mode(0o700)).unwrap();
        }
        let status = Command::new(env::current_exe().unwrap())
            .args(["--exact", "apache_package_rows"])
            .env(CHILD, &root)
            .env("HOME", &root)
            .env("FLYENV_DATA_ROOT", root.join("legacy"))
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .status()
            .unwrap();
        assert!(status.success());
        return;
    };
    let root = Path::new(&prefix);
    assert!(root.join("isolated-test").is_file());
    let app = AppContext::open(root.join("data")).unwrap();
    let call = |route: &str, args: Value| {
        app.request(route, &args.to_string())
            .map(|s| serde_json::from_str::<Value>(&s).unwrap())
    };
    let row = |source: &str| {
        let catalog = call("apache.packageCatalog", json!({"source":source})).unwrap();
        assert_eq!(catalog["program"]["path"], json!(root.join(source)));
        assert_eq!(catalog["rows"].as_array().unwrap().len(), 1);
        catalog["rows"][0].clone()
    };
    let open = |source: &str, action: &str, item: &Value, resume: bool| {
        let name = item["name"].as_str().unwrap();
        call(
            "terminal.catalogOpen",
            json!({"module":"apache","key":format!("{source}:{action}:{name}"),
            "target":{"source":source,"action":action,"name":name,"version":item["version"],"managerPath":root.join(source)},
            "confirmed":!resume,"resumeOnly":resume,"cols":80,"rows":24}),
        )
    };
    let wait = |test: &dyn Fn() -> bool| {
        let until = Instant::now() + Duration::from_secs(10);
        while !test() {
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(25));
        }
    };
    let finish = |session: Value| {
        let args = json!({"id":session["id"]});
        wait(&|| call("terminal.read", args.clone()).unwrap()["finished"] == true);
        call("terminal.close", args).unwrap()
    };
    let port = row("port");
    assert_eq!(port["name"], "apache2");
    let present = Path::new("/opt/local/sbin/apachectl").exists();
    assert_eq!(!port["installed"].as_array().unwrap().is_empty(), present);
    let action = if present { "uninstall" } else { "install" };
    fs::write(root.join("fail-clean"), "").unwrap();
    assert_eq!(
        finish(open("port", action, &port, false).unwrap())["code"],
        23
    );
    fs::remove_file(root.join("fail-clean")).unwrap();
    if present {
        fs::write(root.join("port-apache2"), "").unwrap();
    }
    assert_eq!(
        finish(open("port", action, &port, false).unwrap())["code"],
        0
    );
    assert_eq!(root.join("port-apache2").exists(), !present);

    let item = row("brew");
    assert_eq!(item["name"], "httpd");
    let install = |resume| open("brew", "install", &item, resume);
    fs::write(root.join("cancel-test"), "").unwrap();
    let session = install(false).unwrap();
    wait(&|| root.join("cancel-ready").exists());
    assert_eq!(install(true).unwrap()["id"], session["id"]);
    call("terminal.write", json!({"id":session["id"],"data":"\x03"})).unwrap();
    wait(&|| root.join("canceling").exists());
    fs::remove_file(root.join("cancel-test")).unwrap();
    assert_eq!(finish(session)["canceled"], true);
    assert!(!root.join("brew-httpd").exists());
    assert_eq!(finish(install(false).unwrap())["code"], 0);
    assert_eq!(row("brew")["installed"], json!(["2.4.65"]));
    assert_eq!(install(false).unwrap_err().code, "catalogChanged");
    assert_eq!(
        finish(open("brew", "uninstall", &item, false).unwrap())["code"],
        0
    );
    assert_eq!(row("brew")["installed"], json!([]));
    let calls = fs::read_to_string(root.join("calls")).unwrap();
    assert!(calls.contains("port search --name --line --regex ^apache[0-9]*$"));
    assert!(calls.contains("brew uninstall --formula --verbose homebrew/core/httpd"));
    assert!(!calls.contains("brew tap"));
    app.shutdown().unwrap();
}

#[test]
#[ignore = "Reads the actual Homebrew httpd catalog and installed receipts on macOS"]
fn apache_real_homebrew_catalog() {
    let dir = tempfile::tempdir().unwrap();
    let app = AppContext::open(dir.path().to_owned()).unwrap();
    let catalog: Value = serde_json::from_str(
        &app.request("apache.packageCatalog", r#"{"source":"brew"}"#)
            .unwrap(),
    )
    .unwrap();
    let rows = catalog["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    println!("Apache Homebrew {row}");
    assert_eq!(row["name"], "httpd");
    assert!(row["version"].as_str().unwrap().starts_with("2."));
    assert_eq!(row["installationKnown"], true);
    app.shutdown().unwrap();
}
