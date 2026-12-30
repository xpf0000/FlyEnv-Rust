//! Exercise real default lookup, independently of user-added scan directories.
//! ServerPaths is process-wide, so each choice of RunPath gets a fresh process.
use super::{Outcome, RUNTIMES};
use flyenv_application::AppContext;
use flyenv_platform::paths::macos_default_root;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::Command,
};

fn executable(module: &str, name: &str, version: &str) -> PathBuf {
    match module {
        "node" => format!("nodejs/v{version}/bin/node"),
        "bun" | "deno" | "zig" | "dotnet" | "roadrunner" | "swoole-cli" | "perl" => {
            format!("{module}/{version}/{name}")
        }
        "java" => format!("static-openjdk-{version}/Contents/Home/bin/java"),
        "golang" => format!("static-go-{version}/bin/go"),
        "gradle" => format!("gradle/{version}/bin/gradle"),
        "flutter" if version == "1.2.3" => format!("flutter/{version}/bin/flutter"),
        "flutter" => format!("static-flutter-{version}/flutter/bin/flutter"),
        "rust" if version == "1.2.3" => format!("rust/{version}/rustc/bin/rustc"),
        "rust" => format!("rust-{version}/bin/rustc"),
        _ => format!("{module}-{version}/bin/{name}"),
    }
    .into()
}

fn install(file: &Path, module: &str, answer: &str, second: bool) -> Outcome {
    let bin = file.parent().unwrap();
    fs::create_dir_all(bin)?;
    // Warnings without a final newline must not become part of a version.
    let output = match (module, second) {
        ("maven", true) => format!("printf warning\necho '{answer} (fixture)' >&2"),
        ("gradle" | "golang" | "java", true) => {
            format!("printf warning\nprintf '%s\\n' '{answer}' >&2")
        }
        ("java", false) => format!("echo '{answer}'\necho 'openjdk version \"17.0.1\"' >&2"),
        ("python", true) => format!("echo '{answer}'\nprintf warning >&2"),
        ("python", false) => format!("echo '{answer}'\necho 'Python 3.9.1' >&2"),
        ("maven", false) => format!("printf '%s' '{answer}'\necho warning >&2"),
        _ => format!("printf '%s\\n' '{answer}'"),
    };
    // A version wrapper may resolve files relative to the executable.
    let check = if !second && matches!(module, "java" | "golang" | "python") {
        "test -f ./runtime.marker || exit 18\n"
    } else {
        ""
    };
    fs::write(bin.join("runtime.marker"), "")?;
    fs::write(
        file,
        format!("#!/bin/sh\nprintf x >> \"$0.calls\"\n{check}{output}\n"),
    )?;
    fs::set_permissions(file, fs::Permissions::from_mode(0o700))?;
    if module == "golang" {
        symlink("go", bin.join("gofmt"))?;
    }
    Ok(())
}

fn verify_changed_python(app: &AppContext, home: &Path, app_dir: &Path) -> Outcome {
    let project = home.join("python project");
    fs::create_dir(&project)?;
    let bin = app_dir.join(executable("python", "python3", "1.10.5"));
    let list: Value = serde_json::from_str(&app.request("python.ext.projects", "{}")?)?;
    let save = json!({"revision":list["revision"],"shellDirectory":project,"project":{
        "id":"","path":project,"comment":"","binVersion":"","binBin":bin,"binPath":"",
        "isService":true,"runCommand":"echo launched > ran","runFile":"","commandType":"command",
        "projectPort":3000,"additionalProjectPorts":[],"configPath":[],"logPath":[],"pidPath":"",
        "envVarType":"none","envVar":"","envFile":"","runInTerminal":false,"isSudo":false
    }});
    let saved: Value =
        serde_json::from_str(&app.request("python.ext.saveProject", &save.to_string())?)?;
    assert_eq!(saved["items"][0]["binVersion"], "1.10.5");
    // Revalidation must run in the same directory and see the new stdout,
    // even when stderr still reports the saved version.
    fs::write(
        &bin,
        "#!/bin/sh\ntest -f runtime.marker || exit 18\necho 'Python 2.0.0'\necho 'Python 1.10.5' >&2\n",
    )?;
    let start = json!({"id":saved["items"][0]["id"]});
    assert_eq!(
        app.request("python.ext.projectStart", &start.to_string())
            .unwrap_err()
            .code,
        "selection"
    );
    assert!(!project.join("ran").exists());
    Ok(())
}

fn check(home: &Path, mode: &str) -> Outcome {
    let root = macos_default_root(home);
    let old = home.join("Library/PhpWebStudy");
    let new = home.join("Library/FlyEnv");
    let custom = home.join("custom data");
    let (active, inactive) = match mode {
        "old" | "explicit-profile" => (&old, vec![&new]),
        "new" => (&new, vec![]),
        "override" => (&custom, vec![&old, &new]),
        _ => panic!("unknown mode"),
    };
    let app_dir = active.join("app");
    let full = mode == "old";
    let isolated = matches!(mode, "override" | "explicit-profile");
    let cases = RUNTIMES
        .iter()
        .copied()
        .filter(|(module, _, _)| full || matches!(*module, "node" | "bun" | "flutter" | "rust"))
        .collect::<Vec<_>>();
    for &(module, command, banner) in &cases {
        for version in ["1.2.3", "1.10.5"] {
            let bin = app_dir.join(executable(module, command, version));
            install(
                &bin,
                module,
                &banner.replace('@', version),
                version == "1.2.3",
            )?;
        }
        for other in &inactive {
            let bin = other.join("app").join(executable(module, command, "9.0.0"));
            install(&bin, module, &banner.replace('@', "9.0.0"), false)?;
        }
    }
    // Rust enumerates direct release directories, excluding symlinks.
    let linked = home.join("linked");
    install(
        &linked.join("rustc/bin/rustc"),
        "rust",
        "rustc 8.9.10",
        false,
    )?;
    symlink(linked, app_dir.join("rust/symlink"))?;
    let extra_flutter = home.join("SDKs/flutter/bin/flutter");
    if mode == "new" {
        install(
            &extra_flutter,
            "flutter",
            "Flutter 2.0.0 • channel stable",
            false,
        )?;
    }
    let bun = app_dir.join("bun/1.10.5/bun");
    let copy = app_dir.join("bun/another/bun");
    install(&copy, "bun", "1.10.5", false)?;
    symlink(&bun, home.join("bin/bun"))?;
    fs::write(home.join(".npmrc"), "# user fixture\n")?;
    fs::write(app_dir.join(".npmrc"), "# wrong root\n")?;
    let profile = if mode == "override" {
        home.join("isolated")
    } else {
        root
    };
    let app = AppContext::open(profile)?;
    let user_config = app.request("node.configRead", r#"{"target":"npmrc"}"#);
    if isolated {
        assert_eq!(user_config.unwrap_err().code, "permission");
        let save = json!({"text":"wrong profile","revision":"npmrc:fixture"});
        assert_eq!(
            app.request("node.configSave", &save.to_string())
                .unwrap_err()
                .code,
            "permission"
        );
        assert!(
            app.config_file_for_reveal_target("node", Some("npmrc"))
                .is_err()
        );
        assert_eq!(fs::read(home.join(".npmrc"))?, b"# user fixture\n");
    } else {
        assert_eq!(
            serde_json::from_str::<Value>(&user_config?)?["text"],
            "# user fixture\n"
        );
    }
    let mut problems = vec![];
    for (module, name, _) in cases {
        let req = json!({"mode":"load","targets":[{"module":module,"dirs":[]}]}).to_string();
        let lists: Value = serde_json::from_str(&app.request("application.installed", &req)?)?;
        let selected = lists[0]["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| Path::new(r["bin"].as_str().unwrap()).starts_with(home))
            .map(|r| {
                (
                    PathBuf::from(r["bin"].as_str().unwrap()),
                    r["version"].as_str().unwrap(),
                )
            })
            .collect::<Vec<_>>();
        let mut expected = ["1.10.5", "1.2.3"]
            .map(|version| (app_dir.join(executable(module, name, version)), version))
            .to_vec();
        if module == "bun" {
            expected.insert(1, (copy.clone(), "1.10.5"));
        }
        if module == "flutter" && mode == "new" {
            expected.insert(0, (extra_flutter.clone(), "2.0.0"));
        }
        if expected.len() != selected.len()
            || expected.iter().any(|row| !selected.contains(row))
            || selected.last().is_none_or(|r| r.1 != "1.2.3")
        {
            problems.push(format!(
                "{mode} {module}: {selected:?}, expected {expected:?}"
            ));
        }
        for other in &inactive {
            let bin = other.join("app").join(executable(module, name, "9.0.0"));
            if bin.with_added_extension("calls").exists() {
                problems.push(format!(
                    "{module} probed the unselected root {}",
                    other.display()
                ));
            }
        }
        println!("{mode} {module}: {} private binaries", selected.len());
    }
    assert_eq!(fs::read(bun.with_added_extension("calls"))?, b"x");
    for other in &inactive {
        fs::create_dir_all(other.join("env"))?;
        symlink(other.join("app/nodejs/v9.0.0"), other.join("env/node"))?;
    }
    let versions = || -> Result<Value, Box<dyn std::error::Error>> {
        Ok(serde_json::from_str(
            &app.request("node.ext.localVersions", "{}")?,
        )?)
    };
    let local = versions()?;
    assert_eq!(local["legacyBinding"], false);
    assert!(local["legacyCurrent"].is_null());
    let releases = local["versions"].as_array().unwrap();
    if releases.len() != 2
        || releases.iter().any(|r| {
            !Path::new(r["bin"].as_str().unwrap()).starts_with(&app_dir)
                || (isolated && !r["removalIdentity"].is_null())
        })
    {
        problems.push(format!(
            "Node FlyEnv tab included an unrelated installation: {releases:?}"
        ));
    }
    let selected = app_dir.join("nodejs/v1.2.3");
    fs::create_dir_all(active.join("env"))?;
    symlink(&selected, active.join("env/node"))?;
    let bound = versions()?;
    assert_eq!(bound["legacyBinding"], true);
    assert_eq!(bound["legacyCurrent"], json!(selected.join("bin/node")));
    assert_eq!(bound["versions"], local["versions"]);
    if full && problems.is_empty() {
        verify_changed_python(&app, home, &app_dir)?;
    }
    app.shutdown()?;
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    Ok(())
}

#[test]
fn selected_run_path_finds_each_release_without_custom_dirs() -> Outcome {
    const CHILD: &str = "FLYENV_RUN_PATH_CHILD";
    if let Ok(mode) = env::var(CHILD) {
        let home = env::current_dir()?;
        assert!(
            home.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("flyenv-run-path-")
        );
        assert_eq!(env::var_os("HOME").as_deref(), Some(home.as_os_str()));
        assert!(home.join("bin").is_dir());
        check(&home, &mode)?;
        fs::write(home.join("passed"), "")?;
        return Ok(());
    }
    let mut failed = vec![];
    for mode in ["old", "new", "override", "explicit-profile"] {
        let temp = tempfile::Builder::new()
            .prefix("flyenv-run-path-")
            .tempdir()?;
        let home = temp.path().canonicalize()?;
        let path = home.join("bin");
        fs::create_dir(&path)?;
        let mut child = Command::new(env::current_exe()?);
        child
            .args([
                "--exact",
                "app_dir::selected_run_path_finds_each_release_without_custom_dirs",
                "--nocapture",
            ])
            .current_dir(&home)
            .env_clear()
            .env(CHILD, mode)
            .env(
                "PATH",
                env::join_paths([path, PathBuf::from("/usr/bin"), PathBuf::from("/bin")])?,
            )
            .env("HOME", &home)
            .env("CFFIXED_USER_HOME", &home);
        match mode {
            "override" => {
                child
                    .env("FLYENV_DATA_ROOT", home.join("custom data"))
                    .env("FLYENV_POC_HOME", home.join("isolated"));
            }
            "explicit-profile" => {
                // Even the default path, when explicitly supplied, is isolated.
                child
                    .env("FLYENV_DATA_ROOT", "")
                    .env("FLYENV_POC_HOME", macos_default_root(&home));
            }
            "new" => {
                child.env(
                    "FLUTTER_ROOT",
                    format!("  {}/SDKs/flutter  ", home.display()),
                );
            }
            _ => {}
        }
        if !child.status()?.success() || !home.join("passed").exists() {
            failed.push(mode);
        }
    }
    assert!(failed.is_empty(), "failed root choices {failed:?}");
    Ok(())
}
