use super::Outcome;
use flyenv_application::AppContext;
use flyenv_platform::{paths::macos_default_root, version_cache::VersionCache};
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

fn node(app_dir: &Path, name: &str, script: &str) -> std::io::Result<PathBuf> {
    let bin = app_dir.join(format!("{name}/bin"));
    fs::create_dir_all(&bin)?;
    let file = bin.join("node");
    fs::write(bin.join("marker"), "")?;
    fs::write(
        &file,
        format!(
            "#!/bin/sh\n[ \"$*\" = -v ] && [ -f marker ] || exit 17\nprintf x >> calls\n{script}\n"
        ),
    )?;
    fs::set_permissions(&file, fs::Permissions::from_mode(0o700))?;
    Ok(file)
}

fn rejected_project(app: &AppContext, home: &Path, broken: &Path, wrapper: &Path) -> Outcome {
    let project = home.join("project");
    fs::create_dir(&project)?;
    let before: Value = serde_json::from_str(&app.request("node.ext.projects", "{}")?)?;
    let binding = |bin: &Path| {
        let row = json!({"id":"","path":project,"comment":"","binVersion":"","binBin":bin,"binPath":"",
            "isService":true,"runCommand":"echo launched > ran","runFile":"","commandType":"command",
            "projectPort":3000,"additionalProjectPorts":[],"configPath":[],"logPath":[],"pidPath":"",
            "envVarType":"none","envVar":"","envFile":"","runInTerminal":false,"isSudo":false});
        let input = json!({"revision":before["revision"],"project":row,"shellDirectory":project});
        app.request("node.ext.saveProject", &input.to_string())
    };
    assert_eq!(binding(broken).unwrap_err().code, "selection");
    // A version shown in the scan cannot grant launch authority. This wrapper
    // only works in its own directory and fails independent launch validation.
    let saved: Value = serde_json::from_str(&binding(wrapper)?)?;
    let start = json!({"id":saved["items"][0]["id"]});
    assert_eq!(
        app.request("node.ext.projectStart", &start.to_string())
            .unwrap_err()
            .code,
        "version"
    );
    assert!(!project.join("ran").exists());
    Ok(())
}

fn check(home: &Path) -> Outcome {
    let profile = macos_default_root(home);
    let installs = home.join("Library/PhpWebStudy/app");
    let healthy = node(
        &installs,
        "stdout",
        "echo 'Node v24.14.0+build'; echo v19.3.1 >&2",
    )?;
    let alternate = node(&installs, "stderr", "echo 'Node.js v21.3.0-rc.2' >&2")?;
    let split = node(&installs, "split", "printf 'Node v20.'; echo '11.6' >&2")?;
    let malformed = node(&installs, "unexpected", "echo unknown")?;
    let broken = node(
        &installs,
        "node@22",
        r#"if [ -f restored ]; then echo v22.23.3; exit 0; fi
echo v99.9.9
echo 'dyld: Library not loaded: /fixture/libsimdjson.34.dylib' >&2
exit 134"#,
    )?;
    let calls = |file: &Path| fs::read(file.with_file_name("calls"));
    fs::write(home.join(".npmrc"), "# user only\n")?;
    fs::create_dir_all(&profile)?;
    // A previous successful result from the stderr-first parser must not survive the rule change.
    {
        let cache = VersionCache::new(profile.clone());
        cache.version::<std::io::Error>(
            &healthy,
            "node/-v/1",
            || Ok(()),
            |_| true,
            |_| Ok("19.3.1".into()),
        )?;
        cache.flush()?;
    }
    let app = AppContext::open(profile)?;
    let scan = |mode: &str| -> OutcomeValue {
        let args = json!({"mode":mode,"targets":[{"module":"node","dirs":[]}]});
        let result: Value =
            serde_json::from_str(&app.request("application.installed", &args.to_string())?)?;
        Ok(result[0].clone())
    };
    let row = |report: &Value, key: &str, file: &Path| {
        report[key]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["bin"] == json!(file))
            .cloned()
            .unwrap_or_default()
    };
    let first = scan("load")?;
    let issue = row(&first, "issues", &broken);
    assert_eq!(issue["error"]["code"], "io");
    let message = issue["error"]["message"].as_str().unwrap();
    assert!(
        message.starts_with(
            "./node -v\nv99.9.9\ndyld: Library not loaded: /fixture/libsimdjson.34.dylib\n"
        ),
        "{message}"
    );
    assert!(message.ends_with("exit status: 134"), "{message}");
    assert!(row(&first, "items", &broken).is_null());
    assert_eq!(
        row(&first, "issues", &malformed)["error"]["code"],
        "version"
    );
    assert_eq!(row(&first, "items", &healthy)["version"], "24.14.0");
    assert_eq!(row(&first, "items", &alternate)["version"], "21.3.0");
    assert_eq!(row(&first, "items", &split)["version"], "20.11.6");
    let select = json!({"selected": broken, "dirs": [], "notes": {}});
    assert_eq!(
        app.request("nodePreferences.save", &select.to_string())
            .unwrap_err()
            .code,
        "selection"
    );
    let config: Value =
        serde_json::from_str(&app.request("node.configRead", r#"{"target":"npmrc"}"#)?)?;
    assert_eq!(config["text"], "# user only\n");
    rejected_project(&app, home, &broken, &healthy)?;
    fs::write(broken.with_file_name("restored"), "")?;
    let second = scan("refresh")?;
    assert_eq!(row(&second, "items", &broken)["version"], "22.23.3");
    assert!(row(&second, "issues", &broken).is_null());
    assert_eq!(calls(&broken)?, b"xx");
    assert_eq!(calls(&healthy)?, b"x");
    assert_eq!(calls(&alternate)?, b"x");
    app.shutdown()?;
    Ok(())
}

type OutcomeValue = Result<Value, Box<dyn std::error::Error>>;

#[test]
fn nonzero_exit_is_diagnostic_only_and_refreshable() -> Outcome {
    const CHILD: &str = "FLYENV_NODE_OUTPUT_CHILD";
    if env::var_os(CHILD).is_some() {
        let home = env::current_dir()?;
        assert!(
            home.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("flyenv-node-output-")
        );
        assert_eq!(env::var_os("HOME").as_deref(), Some(home.as_os_str()));
        check(&home)?;
        fs::write(home.join("passed"), "")?;
        return Ok(());
    }
    let tmp = tempfile::Builder::new()
        .prefix("flyenv-node-output-")
        .tempdir()?;
    let home = tmp.path().canonicalize()?;
    let status = Command::new(env::current_exe()?)
        .args([
            "--exact",
            "node_probe::nonzero_exit_is_diagnostic_only_and_refreshable",
            "--nocapture",
        ])
        .current_dir(&home)
        .env_clear()
        .env(CHILD, "1")
        .env("HOME", &home)
        .env("CFFIXED_USER_HOME", &home)
        .env("PATH", "/usr/bin:/bin")
        .status()?;
    assert!(status.success() && home.join("passed").exists());
    Ok(())
}
