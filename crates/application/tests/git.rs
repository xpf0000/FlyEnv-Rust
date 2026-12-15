#![cfg(target_os = "macos")]

use flyenv_application::AppContext;
use flyenv_core::package_manager::homebrew::{HomebrewCoordinator, OwnedService};
use flyenv_module_api::{
    module::SoftwareModule,
    service::{Phase, ServiceStatus},
};
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

const FIXTURE: &str = "FLYENV_GIT_DIAGNOSTIC_TEST";

#[test]
fn git_login_diagnostics_and_owned_install_terminals() {
    if let Some(root) = env::var_os(FIXTURE) {
        run_fixture(&PathBuf::from(root));
        return;
    }
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    for folder in [
        "home",
        "app",
        "brew/bin",
        "brew/Cellar",
        "first/bin",
        "second/bin",
    ] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    let home = root.join("home");
    let brew = root.join("brew");
    let mut child = Command::new(env::current_exe().unwrap());
    let status = child
        .arg("--exact")
        .arg("git_login_diagnostics_and_owned_install_terminals")
        .arg("--nocapture")
        .env(FIXTURE, &root)
        .env("HOME", &home)
        .env("ZDOTDIR", &home)
        .env("CFFIXED_USER_HOME", &home)
        .env("SHELL", "/bin/zsh")
        .env("FLYENV_DATA_ROOT", root.join("legacy"))
        .env("HOMEBREW_PREFIX", &brew)
        .env("HOMEBREW_CELLAR", brew.join("Cellar"))
        .env(
            "PATH",
            env::join_paths([brew.join("bin"), "/usr/bin".into(), "/bin".into()]).unwrap(),
        )
        .status()
        .unwrap();
    assert!(status.success());
}

fn executable(path: &Path, body: &str) {
    fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}

fn value(app: &AppContext, route: &str, body: Value) -> Value {
    let reply = app
        .request(route, &body.to_string())
        .unwrap_or_else(|e| panic!("{route}: {} {}", e.code, e.message));
    serde_json::from_str(&reply).unwrap()
}

fn wait_terminal(app: &AppContext, id: &Value, banner: Option<&str>) -> (Value, String) {
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut after = json!(0);
    let mut output = String::new();
    loop {
        let progress = value(app, "terminal.read", json!({"id":id,"after":after}));
        after = progress["next"].clone();
        output.push_str(progress["data"].as_str().unwrap());
        if progress["finished"] == true || banner.is_some_and(|text| output.contains(text)) {
            return (progress, output);
        }
        assert!(Instant::now() < deadline, "terminal {progress}: {output}");
        thread::sleep(Duration::from_millis(30));
    }
}

fn run_fixture(root: &Path) {
    let brew = root.join("brew/bin/brew");
    let port = root.join("brew/bin/port");
    executable(
        &brew,
        r#"prefix=${0%/bin/brew}
case "$1" in
--prefix) printf '%s\n' "$prefix" ;;
--cellar) printf '%s/Cellar\n' "$prefix" ;;
install) printf '%s\n' "$*" >> "$FLYENV_GIT_DIAGNOSTIC_TEST/actions"; printf 'PRIVATE BREW %s\n' "$*" ;;
*) exit 90 ;;
esac"#,
    );
    executable(
        &port,
        r#"printf 'PRIVATE PORT %s\n' "$*"
exec /bin/sleep 50"#,
    );
    for (folder, version) in [("first", "1.2.3"), ("second", "4.5.6")] {
        let base = root.join(folder).join("bin");
        executable(
            &base.join("git"),
            &format!("printf 'git version {version}\\n'"),
        );
        executable(&base.join("ssh"), "printf 'SSH fixture stderr\\n' >&2");
        executable(
            &base.join("git-lfs"),
            "printf 'Git LFS unavailable\\n' >&2; exit 1",
        );
    }

    let profile = root.join("home/.zprofile");
    let configure = |folder: &str| {
        fs::write(
            &profile,
            format!("export PATH=\"$HOME/../{folder}/bin:$PATH\"\n"),
        )
        .unwrap();
    };
    configure("first");
    let app = AppContext::open(root.join("app")).unwrap();
    let first = value(&app, "git.ext.checkInstalled", json!({}));
    assert_eq!(first["version"], "git version 1.2.3");
    assert_eq!(first["managers"], json!({"brew":true,"port":true}));
    let rows = value(
        &app,
        "git.ext.check",
        json!({"generation":first["generation"]}),
    );
    assert_eq!(rows[0]["ok"], true);
    assert!(
        rows[1]["message"]
            .as_str()
            .unwrap()
            .ends_with("/first/bin/git")
    );
    assert_eq!(rows[2]["message"], "SSH fixture stderr");
    assert_eq!(rows[3]["ok"], false);
    assert_eq!(rows[3]["message"], "Git LFS unavailable");

    configure("second");
    let second = value(&app, "git.ext.checkInstalled", json!({}));
    assert_eq!(second["version"], "git version 4.5.6");
    assert_ne!(first["generation"], second["generation"]);
    assert!(
        app.request(
            "git.ext.check",
            &json!({"generation":first["generation"]}).to_string()
        )
        .is_err()
    );

    for (source, command) in [
        ("official", "PRIVATE BREW install git"),
        (
            "brew",
            "PRIVATE BREW install --formula --verbose homebrew/core/git",
        ),
    ] {
        let args = json!({"source":source,"confirmed":true,"resumeOnly":false,"cols":80,"rows":24});
        let opened = value(&app, "git.ext.openTerminal", args);
        let id = &opened["id"];
        let (finished, output) = wait_terminal(&app, id, None);
        assert_eq!(finished["code"], 0);
        assert!(output.contains(command), "{output}");
        value(&app, "terminal.close", json!({"id":id}));
    }

    let args = json!({"source":"port","confirmed":true,"resumeOnly":false,"cols":80,"rows":24});
    let first = value(&app, "git.ext.openTerminal", args.clone());
    let (_, output) = wait_terminal(&app, &first["id"], Some("PRIVATE PORT install git"));
    assert!(output.contains("PRIVATE PORT install git"));
    let mut resume_args = args;
    resume_args["resumeOnly"] = json!(true);
    let resume = value(&app, "git.ext.openTerminal", resume_args);
    assert_eq!(resume["id"], first["id"]);
    let closed = value(&app, "terminal.close", json!({"id":first["id"]}));
    assert_eq!(closed["canceled"], true);
    assert_eq!(closed["finished"], true);
    app.shutdown().unwrap();
    check_brew_service_gate(root);
}

fn check_brew_service_gate(root: &Path) {
    let bin = root.join("brew/Cellar/private-service/1/bin/private-service");
    fs::create_dir_all(bin.parent().unwrap()).unwrap();
    executable(&bin, "exit 0");
    let packages = HomebrewCoordinator::watching(move || {
        Ok(vec![OwnedService {
            module: "private-service",
            status: ServiceStatus {
                state: Phase::Running,
                generation: 1,
                pid: Some(std::process::id()),
                bin: Some(bin.clone()),
                error: None,
            },
            version: Some("1".into()),
            supports_upgrade_stop: false,
        }])
    });
    let git = flyenv_git::GitModule::new(Arc::default(), Arc::default(), Arc::new(packages));
    let install = git
        .operations()
        .into_iter()
        .find(|op| op.name == "openTerminal")
        .unwrap();
    let journal = root.join("actions");
    let before = fs::read(&journal).unwrap();
    for source in ["official", "brew"] {
        let args = json!({"source":source,"confirmed":true,"resumeOnly":false,"cols":80,"rows":24});
        let error = install.invoke(&args.to_string()).unwrap_err();
        assert_eq!(error.code, "serviceInUse");
    }
    assert_eq!(fs::read(journal).unwrap(), before);
}
