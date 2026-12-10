#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{env, fs, os::unix::fs::PermissionsExt, path::PathBuf};

fn api(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}
#[test]
fn python_layout_checks_preferred_paths_deduplicates_aliases_and_keeps_probe_failures_out_of_selection()
 {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("app");
    let custom = root.path().join("custom");
    let target = custom.join("Python kit/libexec/bin/python");
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(
        &target,
        "#!/bin/sh\ntest \"$1\" = --version && echo 'Python 3.15.0'\n",
    )
    .unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o755)).unwrap();
    let alias = custom.join("Python kit/bin/python3");
    fs::create_dir_all(alias.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&target, &alias).unwrap();
    let broken = custom.join("Broken/bin/python3");
    fs::create_dir_all(broken.parent().unwrap()).unwrap();
    fs::write(&broken, "#!/bin/sh\necho unrelated-version-3.18\n").unwrap();
    fs::set_permissions(&broken, fs::Permissions::from_mode(0o755)).unwrap();
    let app = AppContext::open(data.clone()).unwrap();
    let list = api(
        &app,
        "application.installed",
        json!({"mode":"load","targets":[{"module":"python","dirs":[custom]}]}),
    );
    assert_eq!(list[0]["state"], "ready");
    let rows = list[0]["items"].as_array().unwrap();
    let bin = target.canonicalize().unwrap();
    assert_eq!(
        rows.iter()
            .filter(|r| r["bin"] == bin.to_str().unwrap())
            .count(),
        1
    );
    assert!(
        rows.iter()
            .any(|r| r["bin"] == bin.to_str().unwrap() && r["version"] == "3.15.0")
    );
    assert!(
        list[0]["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["bin"] == broken.canonicalize().unwrap().to_str().unwrap())
    );
    assert!(
        app.request(
            "pythonPreferences.save",
            &json!({"selected":broken,"dirs":[custom],"notes":{}}).to_string()
        )
        .is_err()
    );
    api(
        &app,
        "pythonPreferences.save",
        json!({"selected":bin,"dirs":[custom],"notes":{}}),
    );
    drop(app);
    let reopened = AppContext::open(data).unwrap();
    assert_eq!(
        api(&reopened, "pythonPreferences.get", json!({}))["selected"],
        bin.to_str().unwrap()
    );
}

#[test]
#[ignore = "requires known real installed interpreters and their original installation roots"]
fn installed_python_rows_match_executable_versions_and_original_candidate_paths() {
    let root = tempfile::tempdir().unwrap();
    let bins = env::split_paths(&env::var_os("FLYENV_TEST_PYTHONS").unwrap())
        .map(|p| p.canonicalize().unwrap())
        .collect::<Vec<_>>();
    assert!(bins.len() >= 2);
    let app = AppContext::open(root.path().join("app")).unwrap();
    let dirs: Vec<PathBuf> =
        env::split_paths(&env::var_os("FLYENV_TEST_PYTHON_ROOTS").unwrap_or_default()).collect();
    let rows = api(&app, "python.scan", json!({"dirs":dirs}));
    for bin in bins {
        let output = std::process::Command::new(&bin)
            .arg("--version")
            .output()
            .unwrap();
        assert!(output.status.success());
        let version = String::from_utf8(output.stdout)
            .unwrap()
            .trim()
            .strip_prefix("Python ")
            .unwrap()
            .to_owned();
        let row = rows
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["bin"] == bin.to_str().unwrap())
            .unwrap_or_else(|| panic!("missing {}", bin.display()));
        assert_eq!(row["version"], version);
    }
}
