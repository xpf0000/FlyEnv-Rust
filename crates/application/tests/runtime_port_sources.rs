//! The Homebrew and port launchers here are private fixtures. The only
//! host probes expected are read-only checks for the original port paths.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::Value;
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

#[test]
fn runtime_port_rows_do_not_issue_unrelated_installed_queries() {
    const CHILD: &str = "FLYENV_LANG_PORT_CHILD";
    let Some(dir) = env::var_os(CHILD) else {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        let exe = base.join("port");
        fs::write(&exe,r#"#!/bin/sh
echo "$*" >> "$HOME/calls"
case "$*" in
'search --name --line --regex ^go$')
printf 'go\t1.27.1\tlang\tA compiled, garbage-collected, concurrent programming language developed by Google Inc.\n'
printf 'go\t1.28\tlang\tA compiled, garbage-collected, concurrent programming language with similar wording\n';;
'search --name --line --regex ^python[0-9]*$')
printf 'python999\t3.13.9\tlang\tAn interpreted, object-oriented programming language\n'
printf 'python313\t3.999.2\tlang\tAn interpreted, object-oriented programming language\n';;
'search --name --line --regex ^perl[0-9.]+$')
printf 'perl5.38\t5.38.2\tlang\tPractical Extraction and Report Language\n';;
'search --name --line --regex ^ruby[0-9]*$')
printf 'ruby32\t3.2.1\tlang ruby\tPowerful and clean object-oriented scripting language\n'
printf 'ruby33\t3.3.1\tlang ruby\tPowerful and clean object-oriented scripting language\n'
printf 'ruby34\t3.4.1\tlang\tPowerful and clean object-oriented scripting language\n';;
'installed ruby32 ruby33')
printf 'The following ports are currently installed:\n ruby33 @3.3.1_1 (active)\n';;
*) exit 3;;
esac
"#).unwrap();
        fs::set_permissions(&exe, fs::Permissions::from_mode(0o700)).unwrap();
        let status = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "runtime_port_rows_do_not_issue_unrelated_installed_queries",
                "--nocapture",
            ])
            .env(CHILD, &base)
            .env(
                "PATH",
                env::join_paths([base.as_path(), Path::new("/usr/bin"), Path::new("/bin")])
                    .unwrap(),
            )
            .env("HOME", &base)
            .env("FLYENV_POC_HOME", base.join("private"))
            .status()
            .unwrap();
        assert!(status.success());
        return;
    };
    let dir = PathBuf::from(dir);
    let app = AppContext::open(dir.join("private")).unwrap();
    let query = |key: &str| {
        let response = app
            .request(&format!("{key}.packageCatalog"), r#"{"source":"port"}"#)
            .unwrap();
        let all: Value = serde_json::from_str(&response).unwrap();
        assert_eq!(all["warnings"], serde_json::json!([]), "{all}");
        all["rows"].as_array().unwrap().clone()
    };
    let rows = query("golang");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["version"], "1.27.1");
    let check = |row: &Value, path: &str| {
        assert_eq!(row["installationKnown"], true);
        assert_eq!(
            !row["installed"].as_array().unwrap().is_empty(),
            Path::new(path).exists(),
            "{row}"
        );
    };
    check(&rows[0], "/opt/local/lib/go/bin/gofmt");
    let python = query("python");
    assert_eq!(python.len(), 2);
    for (v, short) in [("3.13.9", "3.13"), ("3.999.2", "3.999")] {
        let row = python.iter().find(|r| r["version"] == v).unwrap();
        check(
            row,
            &format!("/opt/local/Library/Frameworks/Python.framework/Versions/{short}/Python"),
        );
    }
    check(&query("perl")[0], "/opt/local/bin/perl5.38");
    assert!(query("dotnet").is_empty());
    let calls = fs::read_to_string(dir.join("calls")).unwrap();
    assert!(
        !calls.contains("installed") && calls.lines().count() == 3,
        "{calls}"
    );
    // A single erl path cannot describe both Ruby ports. Retain the
    // protected MacPorts result for each individual installation.
    let ruby = query("ruby");
    assert_eq!(ruby.len(), 2);
    for name in ["ruby32", "ruby33"] {
        let item = ruby.iter().find(|v| v["name"] == name).unwrap();
        assert_eq!(item["installationKnown"], true);
        assert_eq!(
            !item["installed"].as_array().unwrap().is_empty(),
            name == "ruby33"
        );
    }
    assert_eq!(
        fs::read_to_string(dir.join("calls"))
            .unwrap()
            .lines()
            .last(),
        Some("installed ruby32 ruby33")
    );
    app.shutdown().unwrap();
}
