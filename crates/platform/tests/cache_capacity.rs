//! Reopen the actual persisted cache beyond the former 256-entry and 2 MiB limits.
#![cfg(unix)]
use flyenv_platform::version_cache::VersionCache;
use serde_json::{Value, json};
use std::{
    fs, io,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

const FILES: usize = 300;

#[test]
fn capacity_session() {
    let Some(root) = std::env::var_os("FLYENV_TEST_CAPACITY_HOME") else {
        return;
    };
    let root = PathBuf::from(root);
    let reverse = std::env::var_os("FLYENV_TEST_CAPACITY_REVERSE").is_some();
    let cache = VersionCache::new(root.join("data"));
    let mut commands = 0;
    for position in 0..FILES {
        let index = if reverse {
            FILES - 1 - position
        } else {
            position
        };
        let bin = root.join(format!("probes/bin-{index}"));
        let version = cache
            .version(
                &bin,
                if index % 2 == 0 { "a/v1" } else { "b/v1" },
                || Ok(()),
                |v| v.parse::<usize>().is_ok(),
                |path| -> io::Result<String> {
                    // Invoke the same system interpreter for each unique executable script.
                    let output = Command::new("/bin/sh").arg(path).arg("-v").output()?;
                    assert!(output.status.success());
                    commands += 1;
                    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
                },
            )
            .unwrap();
        assert_eq!(version, index.to_string());
    }
    cache.flush().unwrap();
    drop(cache);
    let snapshot: Value =
        serde_json::from_slice(&fs::read(root.join("data/version-cache/probes.json")).unwrap())
            .unwrap();
    let retained = snapshot["entries"].as_array().unwrap().len();
    let result = json!({
        "pid": std::process::id(), "candidates": FILES, "commands": commands,
        "hits": FILES - commands, "persisted": retained, "reverse": reverse
    });
    fs::write(root.join("result.json"), result.to_string()).unwrap();
}

fn session(root: &Path, reverse: bool) -> Value {
    let mut child = Command::new(std::env::current_exe().unwrap());
    child
        .args(["--exact", "capacity_session"])
        .env("FLYENV_TEST_CAPACITY_HOME", root)
        .env_remove("FLYENV_TEST_CAPACITY_REVERSE");
    if reverse {
        child.env("FLYENV_TEST_CAPACITY_REVERSE", "1");
    }
    let output = child.output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    serde_json::from_slice(&fs::read(root.join("result.json")).unwrap()).unwrap()
}

#[test]
fn larger_working_set_reuses_every_probe_after_restart() {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path().canonicalize().unwrap();
    let probes = root.join("probes");
    fs::create_dir(&probes).unwrap();
    for index in 0..FILES {
        let path = probes.join(format!("bin-{index}"));
        fs::write(&path, format!("#!/bin/sh\necho {index}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let cold = session(&root, false);
    let same_order = session(&root, false);
    let reversed = session(&root, true);
    assert_ne!(cold["pid"], same_order["pid"]);
    assert_ne!(same_order["pid"], reversed["pid"]);
    assert_eq!(cold["commands"], FILES);
    assert_eq!(cold["persisted"], FILES);
    for warm in [&same_order, &reversed] {
        assert_eq!(warm["persisted"], FILES);
        assert_eq!(warm["commands"], 0);
        assert_eq!(warm["hits"], FILES);
    }
    println!(
        "{}",
        json!({"cold":cold,"same_order_restart":same_order,"reversed_restart":reversed})
    );

    // Simulate an existing valid schema file from a module with a structured value.
    // One missing entry forces a new save, including the large existing value.
    let file = root.join("data/version-cache/probes.json");
    let mut snapshot: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    let entries = snapshot["entries"].as_array_mut().unwrap();
    let mut large = entries.pop().unwrap();
    large["key"]["rule"] = json!("large/metadata");
    large["value"] = json!({"output":"x".repeat(2 * 1024 * 1024)});
    entries.push(large);
    fs::write(&file, serde_json::to_vec(&snapshot).unwrap()).unwrap();
    let repaired = session(&root, false);
    assert_eq!(repaired["commands"], 1);
    assert_eq!(repaired["persisted"], FILES + 1);
    let bytes = fs::metadata(file).unwrap().len();
    assert!(bytes > 2 * 1024 * 1024);
    let large_restart = session(&root, false);
    assert_eq!(large_restart["commands"], 0);
    assert_eq!(large_restart["persisted"], FILES + 1);
    println!(
        "{}",
        json!({"bytes":bytes, "repaired":repaired, "large_restart":large_restart})
    );
}
