//! Only the private executables copied into this child process may change packages.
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
fn nginx_and_redis_package_rows_share_the_mutation_gate_and_keep_exact_targets() {
    const CHILD: &str = "FLYENV_SERVER_PACKAGE_TEST_PREFIX";
    if env::var_os(CHILD).is_none() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        fs::write(root.join("isolated-test"), "").unwrap();
        for name in ["brew", "port"] {
            let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/fixtures/server-catalog/manager.py");
            fs::copy(fixture, root.join(name)).unwrap();
            fs::set_permissions(root.join(name), fs::Permissions::from_mode(0o700)).unwrap();
        }
        let result = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "nginx_and_redis_package_rows_share_the_mutation_gate_and_keep_exact_targets",
            ])
            .env(CHILD, root)
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .status()
            .unwrap();
        assert!(result.success());
        return;
    }
    let prefix = env::var_os(CHILD).unwrap();
    let root = Path::new(&prefix);
    let app = AppContext::open(root.join("data")).unwrap();
    let call = |name: &str, args: Value| {
        app.request(name, &args.to_string())
            .map(|out| serde_json::from_str::<Value>(&out).unwrap())
    };
    let catalog = |module: &str, source: &str| {
        call(
            &format!("{module}.packageCatalog"),
            json!({"source":source}),
        )
        .unwrap()
    };
    let open = |module: &str,
                source: &str,
                action: &str,
                name: &str,
                version: &str,
                resume: bool| {
        call(
            "terminal.catalogOpen",
            json!({"module": module,
        "key":format!("{source}:{action}:{name}"),"target":{"source":source,"action":action,"name":name,"version":version,"managerPath":root.join(source)},
        "confirmed":!resume,"resumeOnly":resume,"cols":80,"rows":24}),
        )
    };
    let finish = |session: Value| {
        let until = Instant::now() + Duration::from_secs(10);
        loop {
            let args = json!({"id":session["id"]});
            let result = call("terminal.read", args.clone()).unwrap();
            if let Some(code) = result["code"].as_u64() {
                call("terminal.close", args).unwrap();
                return code;
            }
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(20));
        }
    };
    for (module, source, name, version) in [
        ("nginx", "brew", "nginx", "1.28.0"),
        ("nginx", "port", "nginx", "1.28.0"),
        ("redis", "brew", "fixture/cache/redis@7", "7.4.7"),
        ("redis", "port", "redis7", "7.4.7"),
        ("etcd", "brew", "etcd", "3.7.4"),
    ] {
        assert_eq!(
            catalog(module, source)["program"]["path"],
            json!(root.join(source))
        );
        if module == "nginx" && source == "brew" {
            fs::write(root.join("pause"), "").unwrap();
            let session = open(module, source, "install", name, version, false).unwrap();
            assert_eq!(
                open(module, source, "install", name, version, true).unwrap()["id"],
                session["id"]
            );
            assert_eq!(
                open("redis", "port", "install", "redis7", "7.4.7", false)
                    .unwrap_err()
                    .message,
                "terminal.brew_busy"
            );
            assert_eq!(call("terminal.open",json!({"module":"nginx","action":"uninstall","key":"legacy-check","confirmed":false})).unwrap_err().message,"terminal.brew_busy");
            fs::remove_file(root.join("pause")).unwrap();
            assert_eq!(finish(session), 0);
        } else {
            if source == "port" {
                fs::write(root.join("fail-clean"), "").unwrap();
                assert_eq!(
                    finish(open(module, source, "install", name, version, false).unwrap()),
                    23
                );
                fs::remove_file(root.join("fail-clean")).unwrap();
            }
            assert_eq!(
                finish(open(module, source, "install", name, version, false).unwrap()),
                0
            );
        }
        let data = catalog(module, source);
        let row = data["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["name"] == name)
            .unwrap();
        assert!(!row["installed"].as_array().unwrap().is_empty());
        if name == "redis7" {
            assert!(row["active"].is_null());
        }
        assert_eq!(
            open(module, source, "install", name, version, false)
                .unwrap_err()
                .code,
            "catalogChanged"
        );
        assert_eq!(
            finish(open(module, source, "uninstall", name, version, false).unwrap()),
            0
        );
    }
    let calls = fs::read_to_string(root.join("calls")).unwrap();
    for verb in ["install", "uninstall"] {
        let command = format!("brew {verb} --formula --verbose homebrew/core/etcd");
        assert_eq!(calls.lines().filter(|line| *line == command).count(), 1);
    }
    assert!(calls.contains("brew uninstall --formula --verbose fixture/cache/redis@7"));
    assert!(calls.contains("port clean -v redis7\nport uninstall --follow-dependents -v redis7"));
    assert!(!calls.lines().any(|line| line.starts_with("brew tap")));
    app.shutdown().unwrap();
}
