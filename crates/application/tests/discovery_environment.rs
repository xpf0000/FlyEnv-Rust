//! Exercise asynchronous startup, list invalidation and both real providers.
#![cfg(unix)]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

fn script(path: &Path, body: &str) {
    fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn test_child(root: &Path) -> Command {
    let executable = std::env::current_exe().unwrap();
    #[cfg(target_os = "macos")]
    let mut child = {
        let policy = format!(
            r#"(version 1)(allow default)
            (deny network-outbound (remote ip "*:*"))
            (deny file-read* process-exec (regex #"/(brew|port|nanobrew|nb)$"))
            (allow file-read* process-exec (subpath {}))
            (deny process-exec (regex #"/(sudo|su|osascript|curl|wget|installer|softwareupdate)$"))"#,
            json!(root)
        );
        let mut command = Command::new("/usr/bin/sandbox-exec");
        command.args(["-p", &policy]).arg(executable);
        command
    };
    #[cfg(not(target_os = "macos"))]
    let mut child = Command::new(executable);
    child
        .env_clear()
        .env("HOME", root)
        .env("ZDOTDIR", root)
        .env("CFFIXED_USER_HOME", root)
        .env("TMPDIR", root)
        .env("FLYENV_DATA_ROOT", root.join("legacy"));
    child
}

#[test]
fn startup_owns_environment_and_both_modules_reuse_it() {
    const CHILD: &str = "FLYENV_TEST_DISCOVERY_ENV_ROOT";
    let Some(root) = std::env::var_os(CHILD).map(PathBuf::from) else {
        let root = tempfile::tempdir().unwrap();
        let root = root.path().canonicalize().unwrap();
        let bin = root.join("bin");
        fs::create_dir(&bin).unwrap();
        script(
            &bin.join("brew"),
            r#"echo "$1" >> "$FLYENV_TEST_DISCOVERY_ENV_ROOT/calls"
case "$1" in --cellar) /bin/cat "$FLYENV_TEST_DISCOVERY_ENV_ROOT/manager-root" ;; --prefix) echo "$FLYENV_TEST_DISCOVERY_ENV_ROOT/prefix" ;; *) exit 1 ;; esac"#,
        );
        let output = test_child(&root)
            .args([
                "--exact",
                "startup_owns_environment_and_both_modules_reuse_it",
                "--nocapture",
            ])
            .env(CHILD, &root)
            .env("PATH", &bin)
            .env("FLYENV_ARCH_REDIS", "1")
            .output()
            .unwrap();
        eprint!("{}", String::from_utf8_lossy(&output.stdout));
        eprint!("{}", String::from_utf8_lossy(&output.stderr));
        assert!(output.status.success());
        return;
    };
    let cellar = root.join("cellar1");
    let moved = root.join("cellar2");
    for (dir, version) in [(&cellar, "89.1"), (&moved, "89.2")] {
        for (formula, binary, banner) in [
            ("nginx", "nginx", "nginx version: nginx/"),
            ("redis", "redis-server", "Redis server v="),
        ] {
            let bin = dir.join(formula).join(version).join("bin");
            fs::create_dir_all(&bin).unwrap();
            script(&bin.join(binary), &format!("echo '{banner}{version}'"));
        }
    }
    fs::write(root.join("manager-root"), cellar.to_str().unwrap()).unwrap();
    let app = AppContext::open(root.join("data")).unwrap();
    let calls = || {
        fs::read_to_string(root.join("calls"))
            .unwrap_or_default()
            .lines()
            .count()
    };
    let until = Instant::now() + Duration::from_secs(4);
    while calls() < 2 {
        assert!(
            Instant::now() < until,
            "startup never discovered the test manager"
        );
        std::thread::sleep(Duration::from_millis(15));
    }
    let query = |mode: &str, version: &str| {
        let targets = ["nginx", "redis"].map(|module| json!({"module":module,"dirs":[]}));
        let result = app
            .request(
                "application.installed",
                &json!({"mode":mode,"targets":targets}).to_string(),
            )
            .unwrap();
        let lists: Vec<Value> = serde_json::from_str(&result).unwrap();
        for row in lists {
            assert_eq!(row["state"], "ready", "{row}");
            assert!(
                row["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|i| i["version"] == version),
                "{row}"
            );
        }
    };
    query("load", "89.1");
    query("refresh", "89.1");
    app.request("application.invalidateInstallations", "{}")
        .unwrap();
    query("load", "89.1");
    let check_catalogs = || {
        for id in ["redis", "nginx", "redis", "nginx"] {
            let route = format!("{id}.packageManagers");
            let managers: Value =
                serde_json::from_str(&app.request(&route, "{}").unwrap()).unwrap();
            assert_eq!(managers["brew"], true);
        }
    };
    check_catalogs();
    assert_eq!(calls(), 2);
    fs::write(root.join("manager-root"), moved.to_str().unwrap()).unwrap();
    app.request("application.redetectEnvironment", "{}")
        .unwrap();
    query("load", "89.2");
    check_catalogs();
    assert_eq!(calls(), 4);
    // Replacing the manager at the same PATH entry must invalidate a ready L1 list.
    fs::write(root.join("manager-root"), cellar.to_str().unwrap()).unwrap();
    let bin = root.join("bin/brew");
    let replacement = bin.with_extension("new");
    fs::copy(&bin, &replacement).unwrap();
    fs::rename(replacement, &bin).unwrap();
    query("load", "89.1");
    check_catalogs();
    assert_eq!(calls(), 6);
    println!(
        "test manager commands: startup=2, two-module load/refresh/list invalidation=0, explicit redetect=2, replaced manager=2"
    );
    app.shutdown().unwrap();
}

#[cfg(target_os = "macos")]
#[test]
fn login_path_is_shared_by_brew_entry_points_and_refreshes_on_redetect() {
    const TEST: &str = "login_path_is_shared_by_brew_entry_points_and_refreshes_on_redetect";
    const CHILD: &str = "FLYENV_TEST_BREW_LOGIN_ROOT";
    fn set_profile(root: &Path, name: &str) {
        let profile = format!(
            "printf 'profile notice\\n'\nprintf 'login\\n' >> \"$HOME/login-calls\"\nexport PATH=\"$HOME/{name}/bin:$PATH\"\n"
        );
        for file in [".zprofile", ".bash_profile"] {
            fs::write(root.join(file), &profile).unwrap();
        }
    }
    let Some(root) = std::env::var_os(CHILD).map(PathBuf::from) else {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let inherited = root.join("inherited");
        fs::create_dir(&inherited).unwrap();
        script(
            &inherited.join("brew"),
            r#"case "$*" in
--cellar) echo "$HOME/inherited/Cellar";;
--prefix) echo "$HOME/inherited";;
*) echo 'wrong PATH entry' >&2; exit 73;;
esac"#,
        );
        for (name, version) in [("first prefix", "89.1.0"), ("second prefix", "89.2.0")] {
            let prefix = root.join(name);
            let bin = prefix.join("bin");
            let nginx = prefix.join("custom Cellar/nginx").join(version).join("bin");
            fs::create_dir_all(&bin).unwrap();
            fs::create_dir_all(&nginx).unwrap();
            let runner = prefix.join("brew-runner");
            script(
                &runner,
                &format!(
                    r#"prefix=${{0%/bin/brew}}
case "$*" in
--cellar) printf '%s\n' "$prefix/custom Cellar";;
--prefix) printf '%s\n' "$prefix";;
--version) echo 'Homebrew {version}';;
"info --json --formula nginx") echo '[{{"full_name":"nginx","versions":{{"stable":"{version}"}},"installed":[]}}]';;
*) exit 75;;
esac"#
                ),
            );
            std::os::unix::fs::symlink(&runner, bin.join("brew")).unwrap();
            script(
                &nginx.join("nginx"),
                &format!("echo 'nginx version: nginx/{version}'"),
            );
        }
        set_profile(&root, "first prefix");
        let status = test_child(&root)
            .args(["--exact", TEST, "--nocapture"])
            .env(CHILD, &root)
            .env("PATH", &inherited)
            .status()
            .unwrap();
        assert!(status.success());
        return;
    };
    let app = AppContext::open(root.join("data")).unwrap();
    let call = |route: &str, args: Value| -> Value {
        let response = app.request(route, &args.to_string()).unwrap();
        serde_json::from_str(&response).unwrap()
    };
    let verify = |name, version, login_count| {
        let selected = root.join(name).join("bin/brew");
        let managers = call("nginx.packageManagers", json!({}));
        assert_eq!(managers["brew"], true);
        for _ in 0..4 {
            let catalog = call("nginx.packageCatalog", json!({"source":"brew"}));
            assert_eq!(catalog["program"]["path"], json!(selected));
            assert_eq!(catalog["rows"][0]["version"], version);
            let lists = call(
                "application.installed",
                json!({"mode":"load","targets":[{"module":"nginx","dirs":[]}]}),
            );
            assert!(lists[0]["items"].as_array().unwrap().iter().any(|item| {
                item["version"] == version && item["bin"].as_str().unwrap().contains(name)
            }));
        }
        let session = call(
            "terminal.open",
            json!({"module":"nginx","key":name,"action":"version"}),
        );
        let end = Instant::now() + Duration::from_secs(3);
        loop {
            let output = call("terminal.read", json!({"id":session["id"]}));
            if output["finished"] == true {
                assert_eq!(output["code"], 0);
                assert!(
                    output["data"]
                        .as_str()
                        .unwrap()
                        .contains(&format!("Homebrew {version}"))
                );
                break;
            }
            assert!(Instant::now() < end, "{output}");
            std::thread::sleep(Duration::from_millis(15));
        }
        call("terminal.close", json!({"id":session["id"]}));
        assert_eq!(
            fs::read_to_string(root.join("login-calls"))
                .unwrap()
                .lines()
                .count(),
            login_count
        );
    };
    verify("first prefix", "89.1.0", 1);
    let setup = json!({"session":{"key":"brew-setup","confirmed":true,"resumeOnly":false,"cols":80,"rows":24},"chinese":false});
    assert_eq!(
        app.request("nginx.brewSetup", &setup.to_string())
            .unwrap_err()
            .code,
        "catalogChanged"
    );
    set_profile(&root, "second prefix");
    call("application.redetectEnvironment", json!({}));
    verify("second prefix", "89.2.0", 2);
    app.shutdown().unwrap();
}
