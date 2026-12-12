//! Bind the command to the exact program observed during the installed-list scan.
#![cfg(target_os = "macos")]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

fn private_home(test: impl FnOnce(&Path)) {
    const CHILD: &str = "FLYENV_COMMAND_IDENTITY_FIXTURE";
    if env::var_os(CHILD).is_some() {
        let home = env::current_dir().unwrap();
        assert_eq!(Some(home.as_os_str()), env::var_os("HOME").as_deref());
        assert_eq!(fs::read(".fixture").unwrap(), b"command identity");
        test(&home);
        fs::write(".passed", b"ok").unwrap();
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().canonicalize().unwrap();
    fs::write(home.join(".fixture"), b"command identity").unwrap();
    let status = Command::new(env::current_exe().unwrap())
        .args(["--exact", std::thread::current().name().unwrap()])
        .env_clear()
        .env(CHILD, "1")
        .env("HOME", &home)
        .env("ZDOTDIR", &home)
        .env("TMPDIR", &home)
        .env("PATH", "/usr/bin:/bin")
        .env("FLYENV_DATA_ROOT", home.join("legacy"))
        .current_dir(&home)
        .status()
        .unwrap();
    assert!(status.success());
    assert_eq!(fs::read(home.join(".passed")).unwrap(), b"ok");
}

fn program(dir: &Path, relative: &str, script: &str) -> PathBuf {
    let file = dir.join(relative);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, format!("#!/bin/sh\n{script}\n")).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o700)).unwrap();
    file
}

fn row(app: &AppContext, dir: &Path, module: &str, bin: &Path) -> Value {
    let query = json!({"mode":"refresh","targets":[{"module":module,"dirs":[dir]}]});
    let report: Value = serde_json::from_str(
        &app.request("application.installed", &query.to_string())
            .unwrap(),
    )
    .unwrap();
    assert_eq!(report[0]["state"], "ready");
    report[0]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["bin"] == json!(bin))
        .unwrap()
        .clone()
}

fn alias(app: &AppContext, module: &str, bin: &Path) -> flyenv_shared::Result<String> {
    let state: Value =
        serde_json::from_str(&app.request("application.commandEnvironment", "{}")?).unwrap();
    assert_eq!(state["isolated"], true);
    app.request(
        "application.changeAlias",
        &json!({"module":module,"bin":bin,"name":"bound","id":null,
        "revision":state["revision"],"confirmed":false})
        .to_string(),
    )
}

#[test]
fn later_probe_cannot_replace_an_earlier_cache_hit_before_command_binding() {
    private_home(|home| {
        let app = AppContext::open(home.join("app")).unwrap();
        let dir = home.join("custom");
        let first = program(
            &dir,
            "one/bin/nginx",
            r#"echo probe >> "$HOME/count"
echo nginx/1.25.1"#,
        );
        assert_eq!(row(&app, &dir, "nginx", &first)["version"], "1.25.1");
        program(
            &dir,
            "two/bin/nginx",
            r#"printf '#!/bin/sh\necho nginx/1.26.1\n' > "$HOME/custom/one/bin/nginx"
echo nginx/1.27.1"#,
        );
        assert_eq!(row(&app, &dir, "nginx", &first)["version"], "1.25.1");
        assert_eq!(fs::read_to_string(home.join("count")).unwrap(), "probe\n");
        assert!(fs::read_to_string(&first).unwrap().contains("nginx/1.26.1"));
        assert_eq!(alias(&app, "nginx", &first).unwrap_err().code, "selection");
        assert!(!home.join("app/command-env/alias/bound").exists());
        assert_eq!(row(&app, &dir, "nginx", &first)["version"], "1.26.1");
        alias(&app, "nginx", &first).unwrap();
    });
}

#[test]
fn php_cli_replacement_invalidates_alias_even_when_fpm_is_unchanged() {
    private_home(|home| {
        let app = AppContext::open(home.join("app")).unwrap();
        let dir = home.join("custom");
        let fpm = program(&dir, "sbin/php-fpm", "echo 'PHP 8.3.0 (fpm-fcgi)'");
        let cli = program(&dir, "bin/php", "echo original");
        assert_eq!(row(&app, &dir, "php", &fpm)["phpBin"], json!(cli));
        let other = program(&dir, "bin/other", "echo replacement");
        fs::rename(other, &cli).unwrap();
        assert_eq!(alias(&app, "php", &fpm).unwrap_err().code, "selection");
        assert!(!home.join("app/command-env/alias/bound").exists());
        assert_eq!(row(&app, &dir, "php", &fpm)["phpBin"], json!(cli));
        alias(&app, "php", &fpm).unwrap();
    });
}
