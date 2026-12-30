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

#[test]
#[ignore = "requires two real Python 3 installations with venv support"]
fn bound_python_projects_keep_each_virtual_environment_and_release_private_launchers() {
    use std::process::Command;
    use std::time::{Duration, Instant};

    let root = tempfile::tempdir().unwrap();
    let base = root.path().canonicalize().unwrap();
    let home = base.join("app");
    let app = AppContext::open(home.clone()).unwrap();
    let mut cases = Vec::new();
    for (i, executable) in env::split_paths(&env::var_os("FLYENV_TEST_PYTHONS").unwrap())
        .take(2)
        .enumerate()
    {
        let project = base.join(format!("project's {i}"));
        fs::create_dir(&project).unwrap();
        let venv = project.join("env");
        assert!(
            Command::new(&executable)
                .args(["-m", "venv", "--copies", "--without-pip"])
                .arg(&venv)
                .status()
                .unwrap()
                .success()
        );
        let bin = venv.join("bin/python3").canonicalize().unwrap();
        assert!(bin.starts_with(&venv));
        let site = Command::new(&bin)
            .args([
                "-c",
                "import sysconfig; print(sysconfig.get_path('purelib'))",
            ])
            .output()
            .unwrap();
        assert!(site.status.success());
        let site = PathBuf::from(String::from_utf8(site.stdout).unwrap().trim());
        assert!(site.starts_with(&venv));
        fs::write(
            site.join("flyenv_private_probe.py"),
            format!("value = {i}\n"),
        )
        .unwrap();
        fs::write(
            project.join("probe.py"),
            r#"#!/usr/bin/env python3
import json, os, subprocess, sys, time
from flyenv_private_probe import value
from pathlib import Path
receipt = subprocess.check_output(["python3", "-c", "import sys;print(sys.prefix)"], text=True).strip()
Path("result.json").write_text(json.dumps([sys.prefix, receipt, value, os.environ["FLYENV_PROBE"]]))
time.sleep(60)
"#,
        )
        .unwrap();
        cases.push((project, venv, bin));
    }
    assert_eq!(cases.len(), 2);
    let dirs = cases.iter().map(|(_, venv, _)| venv).collect::<Vec<_>>();
    let rows = api(&app, "python.scan", json!({"dirs":dirs}));
    let mut ids = Vec::new();
    for (i, (project, _, bin)) in cases.iter().enumerate() {
        let installed = rows
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["bin"] == json!(bin));
        assert!(installed.is_some(), "missing {}", bin.display());
        let list = api(&app, "python.ext.projects", json!({}));
        let saved = api(
            &app,
            "python.ext.saveProject",
            json!({"revision":list["revision"], "project":{
                "id":"","comment":"","path":project,"binBin":bin,"binVersion":"","binPath":"",
                "isService":true,"commandType":if i == 0 {"command"} else {"file"},"runCommand":"exec python probe.py","runFile":"probe.py",
                "projectPort":3000+i,"additionalProjectPorts":[],"configPath":[],"logPath":[],"pidPath":"",
                "isSudo":false,"envVarType":"specify","envVar":"FLYENV_PROBE=project scope","envFile":"","runInTerminal":false
            }}),
        );
        let id = json!({"id":saved["items"][0]["id"]});
        assert_eq!(
            api(&app, "python.ext.projectStart", id.clone())["state"],
            "running"
        );
        ids.push(id);
    }
    for (i, (project, venv, _)) in cases.iter().enumerate() {
        let until = Instant::now() + Duration::from_secs(5);
        let result: Value = loop {
            if let Ok(data) = fs::read(project.join("result.json"))
                && let Ok(value) = serde_json::from_slice(&data)
            {
                break value;
            }
            assert!(
                Instant::now() < until,
                "No virtual environment receipt for project {i}"
            );
            std::thread::sleep(Duration::from_millis(15));
        };
        assert_eq!(result, json!([venv, venv, i, "project scope"]));
        let mode = fs::metadata(project.join("probe.py"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o111, 0);
    }
    let runtime = home.join("python/project-runtimes");
    assert_eq!(fs::read_dir(&runtime).unwrap().count(), 2);
    let sibling = |app: &AppContext| {
        api(app, "python.ext.projectStatuses", json!({}))
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == ids[1]["id"])
            .unwrap()
            .clone()
    };
    let before = sibling(&app);
    assert_eq!(before["state"], "running");
    assert_eq!(
        api(&app, "python.ext.projectStop", ids[0].clone())["state"],
        "stopped"
    );
    let removed = &cases[0].2;
    fs::rename(removed, removed.with_extension("removed")).unwrap();
    assert!(
        app.request("python.ext.projectStart", &ids[0].to_string())
            .is_err()
    );
    assert_eq!(sibling(&app), before);
    assert_eq!(fs::read_dir(&runtime).unwrap().count(), 1);
    api(&app, "application.shutdown", json!({}));
    assert_eq!(fs::read_dir(&runtime).unwrap().count(), 0);
}

#[test]
fn python_keeps_the_first_usable_executable_in_each_root_or_one_failure() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("app");
    let custom = root.path().canonicalize().unwrap().join("custom");
    for (name, first, second) in [
        ("one", "broken", "Python 3.11.7"),
        ("two", "Python 3.10.0", "Python 3.12.0"),
        ("three", "broken", "bad"),
        ("four", "Python 3.11.7", "bad"),
    ] {
        for (exe, output) in [("python", first), ("python3", second)] {
            let bin = custom.join(name).join("bin").join(exe);
            fs::create_dir_all(bin.parent().unwrap()).unwrap();
            fs::write(&bin, format!("#!/bin/sh\necho '{output}'\n")).unwrap();
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    // Root discovery prefers bin/python3. Explicit bin roots also expose
    // the unversioned launcher, including when the earlier probe failed.
    let mut dirs = vec![custom.clone()];
    dirs.extend(["one", "two", "three", "four"].map(|name| custom.join(name).join("bin")));
    let app = AppContext::open(data).unwrap();
    let results = api(
        &app,
        "application.installed",
        json!({
            "mode":"load", "targets":[{"module":"python","dirs":dirs}]
        }),
    );
    let local = |key: &str| {
        results[0][key]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| {
                r["bin"]
                    .as_str()
                    .unwrap()
                    .starts_with(custom.to_str().unwrap())
            })
            .collect::<Vec<_>>()
    };
    let items = local("items");
    let issues = local("issues");
    assert_eq!(issues.len(), 1, "{issues:?}");
    assert_eq!(issues[0]["installDir"], json!(custom.join("three")));
    assert_eq!(items.len(), 3, "{items:?}");
    assert!(
        items
            .iter()
            .any(|r| r["bin"] == json!(custom.join("two/bin/python")) && r["version"] == "3.10.0")
    );
    assert_eq!(items.iter().filter(|r| r["version"] == "3.11.7").count(), 2);
}
