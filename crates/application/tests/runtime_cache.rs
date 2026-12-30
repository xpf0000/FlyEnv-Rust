//! Count version commands independently of directory enumeration. A new
//! AppContext in the same process could accidentally reuse a process cache.
#![cfg(target_os = "macos")]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[path = "runtime_cache/app_dir.rs"]
mod app_dir;

const RUNTIMES: &[(&str, &str, &str)] = &[
    ("bun", "bun", "@"),
    ("deno", "deno", "deno @ (release, aarch64-apple-darwin)"),
    ("dotnet", "dotnet", "@"),
    (
        "erlang",
        "erl",
        "Erlang (SMP,ASYNC_THREADS) (BEAM) emulator version @",
    ),
    ("flutter", "flutter", "Flutter @ • channel stable"),
    ("golang", "go", "go version go@ darwin/arm64"),
    ("gradle", "gradle", "Gradle @"),
    ("java", "java", "openjdk version \"@\""),
    ("maven", "mvn", "Apache Maven @"),
    ("node", "node", "v@"),
    ("perl", "perl", "This is perl (v@) built for darwin"),
    ("python", "python3", "Python @"),
    ("roadrunner", "rr", "rr version @ (build time)"),
    ("ruby", "ruby", "ruby @ (release) [arm64-darwin]"),
    ("rust", "rustc", "rustc @ (hash date)"),
    ("swoole-cli", "swoole-cli", "Swoole @ (cli)"),
    ("zig", "zig", "@"),
];

fn fixture(root: &Path, name: &str, format: &str, version: &str) -> Outcome {
    let dir = root.join("bin");
    fs::create_dir_all(&dir)?;
    let exe = dir.join(name);
    let answer = format.replace('@', version);
    fs::write(
        &exe,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$(/usr/bin/dirname \"$0\")/calls\"\nprintf '%s\\n' '{answer}'\n"
        ),
    )?;
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o700))?;
    if name == "go" && !dir.join("gofmt").exists() {
        std::os::unix::fs::symlink("go", dir.join("gofmt"))?;
    }
    Ok(())
}

fn scan(home: &Path, first_version: &str) -> Outcome {
    assert_eq!(
        env::var_os("HOME").map(PathBuf::from).as_deref(),
        Some(home)
    );
    assert!(home.join("private-fixture").is_file());
    let app = AppContext::open(home.join("state"))?;
    for &(module, exe, _) in RUNTIMES {
        let dirs = ["first", "other"].map(|slot| home.join(module).join(slot));
        let input = json!({"mode":"refresh","targets":[{"module":module,"dirs":dirs}]});
        let report: Value =
            serde_json::from_str(&app.request("application.installed", &input.to_string())?)?;
        let items = report[0]["items"]
            .as_array()
            .ok_or("missing installed rows")?;
        let mut matches = Vec::new();
        for (dir, expected) in dirs.iter().zip([first_version, "2.9.1"]) {
            let bin = json!(dir.join("bin").join(exe));
            let rows: Vec<_> = items.iter().filter(|row| row["bin"] == bin).collect();
            assert_eq!(
                rows.len(),
                1,
                "{module} {bin}, state {}",
                report[0]["state"]
            );
            assert_eq!(rows[0]["version"], expected, "{module} {bin}");
            matches.push(rows[0]["bin"].clone());
        }
        assert_ne!(matches[0], matches[1]);
    }
    app.shutdown()?;
    Ok(())
}

#[test]
fn runtime_versions_across_processes() -> Outcome {
    if let Some(path) = env::var_os("FLYENV_CACHE_TEST_CHILD") {
        return scan(Path::new(&path), &env::var("FLYENV_CACHE_TEST_VERSION")?);
    }
    let temp = tempfile::tempdir()?;
    let home = temp.path().canonicalize()?;
    fs::write(home.join("private-fixture"), b"")?;
    let mut cold = vec![];
    for (phase, version) in [
        ("cold", "2.10.0"),
        ("warm", "2.10.0"),
        ("changed", "2.11.10"),
    ] {
        for &(module, name, format) in RUNTIMES {
            let dir = home.join(module);
            if phase != "warm" {
                fixture(&dir.join("first"), name, format, version)?;
            }
            if phase == "cold" {
                fixture(&dir.join("other"), name, format, "2.9.1")?;
            }
        }
        let status = Command::new(env::current_exe()?)
            .args([
                "--exact",
                "runtime_versions_across_processes",
                "--nocapture",
            ])
            .env_clear()
            .env("HOME", &home)
            .env("CFFIXED_USER_HOME", &home)
            .env("PATH", "/usr/bin:/bin")
            .env("FLYENV_CACHE_TEST_CHILD", &home)
            .env("FLYENV_CACHE_TEST_VERSION", version)
            .status()?;
        assert!(status.success(), "{phase} scan failed");
        for (index, &(module, _, _)) in RUNTIMES.iter().enumerate() {
            let count = |slot: &str| {
                fs::read_to_string(home.join(module).join(slot).join("bin/calls"))
                    .map(|s| s.lines().count())
            };
            let counts = [count("first")?, count("other")?];
            println!("{phase} {module} enumerated 2 matching rows, cumulative calls {counts:?}");
            if phase == "cold" {
                assert!(counts[0] > 0 && counts[0] == counts[1]);
                cold.push(counts);
            } else {
                let [first, other] = cold[index];
                let expected = if phase == "changed" { first * 2 } else { first };
                assert_eq!(counts, [expected, other], "{phase} {module}");
            }
        }
    }
    Ok(())
}

#[path = "runtime_cache/node_probe.rs"]
mod node_probe;
