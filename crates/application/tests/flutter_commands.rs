//! Keep PATH and the device selection private while driving the real Flutter bridge.
#![cfg(target_os = "macos")]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{env, fs, os::unix::fs::PermissionsExt, path::Path, process::Command};

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn general_and_quick_actions_use_the_selected_sdk_and_project() -> Outcome {
    if let Some(home) = env::var_os("FLYENV_FLUTTER_COMMANDS_CHILD") {
        return exercise(Path::new(&home));
    }
    let temp = tempfile::tempdir()?;
    let home = temp.path().canonicalize()?;
    let tools = home.join("isolated sdk/bin");
    fs::create_dir_all(&tools)?;
    // This executable records actual argv boundaries, cwd and program, not the
    // display text returned by the task. No remote SDK or device is involved.
    let recorder = r#"#!/bin/sh
set -eu
{
  printf '%s\t%s' "$0" "$PWD"
  for arg do printf '\t%s' "$arg"; done
  printf '\n'
} >> "$HOME/calls"
case "$1" in
  test) printf 'controlled failure\n' >&2; exit 17 ;;
  analyze) printf 'discard this\n'; printf '%0120000d' 0; printf '尾部\n' >&2 ;;
  *) printf 'complete\n' ;;
esac
"#;
    for name in ["flutter", "dart", "adb"] {
        let file = tools.join(name);
        fs::write(&file, recorder)?;
        fs::set_permissions(file, fs::Permissions::from_mode(0o700))?;
    }
    let status = Command::new(env::current_exe()?)
        .args([
            "--exact",
            "general_and_quick_actions_use_the_selected_sdk_and_project",
            "--nocapture",
        ])
        .current_dir(&home)
        .env_clear()
        .env("HOME", &home)
        .env("CFFIXED_USER_HOME", &home)
        .env(
            "PATH",
            env::join_paths([tools.as_path(), Path::new("/usr/bin"), Path::new("/bin")])?,
        )
        .env("FLYENV_FLUTTER_COMMANDS_CHILD", &home)
        .status()?;
    assert!(status.success());
    Ok(())
}

fn exercise(home: &Path) -> Outcome {
    let app = AppContext::open(home.join("state"))?;
    let project = home.join("中文 project");
    fs::create_dir(&project)?;
    let calls = home.join("calls");
    let call = |op: &str, input: Value| -> Result<Value, Box<dyn std::error::Error>> {
        Ok(serde_json::from_str(&app.request(
            &format!("flutter.ext.{op}"),
            &input.to_string(),
        )?)?)
    };
    let general =
        |action: &str, arg: &str| call("advancedAction", json!({"action":action, "arg":arg}));
    let quick = |action: &str| call("quickAction", json!({"action":action,"projectDir":project}));
    let dir = project.to_str().ok_or("non-UTF8 temp directory")?;
    for action in ["run", "build-apk", "build-appbundle"] {
        let refusal = quick(action)?;
        assert_eq!(refusal["ok"], false);
        assert!(
            refusal["message"]
                .as_str()
                .is_some_and(|msg| msg.contains("pubspec.yaml"))
        );
    }
    assert_eq!(general("clean", dir)?["ok"], false);
    assert_eq!(general("channel-switch", "unlisted")?["ok"], false);
    assert!(!calls.exists());
    fs::write(project.join("pubspec.yaml"), "name: private\n")?;
    let mut expected = Vec::new();
    let mut check = |bin: &str, cwd: &Path, args: &str| -> Outcome {
        expected.push(format!(
            "{}\t{}\t{}",
            home.join("isolated sdk/bin").join(bin).display(),
            cwd.display(),
            args
        ));
        assert_eq!(
            fs::read_to_string(&calls)?.lines().collect::<Vec<_>>(),
            expected
        );
        Ok(())
    };
    for (action, args) in [
        ("doctor", "doctor\t-v"),
        ("upgrade", "upgrade"),
        ("channel-list", "channel"),
        ("channel-switch", "channel\tbeta"),
        ("pub-get", "pub\tget"),
        ("pub-upgrade", "pub\tupgrade"),
        ("pub-outdated", "pub\toutdated"),
        ("pub-deps", "pub\tdeps"),
        ("clean", "clean"),
        ("analyze", "analyze"),
        ("test", "test"),
        ("format", "format\t."),
        ("build-apk", "build\tapk\t--debug"),
        ("build-apk-release", "build\tapk\t--release"),
        ("build-web", "build\tweb"),
        ("build-windows", "build\twindows"),
    ] {
        let needs_project = !matches!(
            action,
            "doctor" | "upgrade" | "channel-list" | "channel-switch"
        );
        let arg = if needs_project {
            dir
        } else if action == "channel-switch" {
            "beta"
        } else {
            ""
        };
        let result = general(action, arg)?;
        assert_eq!(result["ok"], action != "test", "{action}");
        assert_eq!(result["source"], "path");
        assert_eq!(result["cwd"], if needs_project { dir } else { "" });
        let output = result["output"].as_str().ok_or("missing output")?;
        match action {
            "test" => assert_eq!(output, "controlled failure\n"),
            "analyze" => {
                assert_eq!(output.chars().count(), 120_000);
                assert_eq!(output, "0".repeat(119_997) + "尾部\n");
            }
            _ => assert_eq!(output, "complete\n"),
        }
        check(
            if action == "format" {
                "dart"
            } else {
                "flutter"
            },
            if needs_project { &project } else { home },
            args,
        )?;
    }
    for device in [None, Some("device-1:5555"), Some("device-2")] {
        if let Some(id) = device {
            let changed = call(
                "androidDeviceAction",
                json!({"action":"set-target","deviceId":id}),
            )?;
            assert_eq!(changed["ok"], true, "{changed}");
            assert_eq!(changed["targetDevice"], id);
        }
        let run = device.map_or_else(|| "run".to_owned(), |id| format!("run\t-d\t{id}"));
        for (action, args) in [
            ("run", run.as_str()),
            ("build-apk", "build\tapk"),
            ("build-appbundle", "build\tappbundle"),
        ] {
            let result = quick(action)?;
            assert_eq!(result["ok"], true, "{result}");
            assert_eq!(result["output"], "complete\n");
            check("flutter", &project, args)?;
        }
    }
    println!(
        "16 general actions, 120000-character tail, 9 quick actions and missing-project/invalid-channel guards passed"
    );
    Ok(())
}
