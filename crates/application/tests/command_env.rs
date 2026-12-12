//! macOS installed rows, actual command routes and both shell profiles.
#![cfg(target_os = "macos")]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::{MetadataExt, PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::Command,
};

// The test harness can run other cases in parallel. Give each its own child
// environment, including for the case exercising the default macOS root.
fn private_home(test: fn(&Path)) {
    const CHILD: &str = "FLYENV_TEST_COMMAND_HOME";
    if let Some(home) = env::var_os(CHILD) {
        let home = Path::new(&home);
        assert_eq!(env::current_dir().unwrap(), home);
        assert_eq!(env::var_os("HOME").unwrap(), home);
        assert!(home.starts_with("/private/var/folders") || home.starts_with("/private/tmp"));
        assert_eq!(fs::read(".fixture").unwrap(), b"private command test");
        test(home);
        fs::write(".passed", b"ok").unwrap();
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().canonicalize().unwrap().join("private home");
    fs::create_dir(&home).unwrap();
    fs::write(home.join(".fixture"), b"private command test").unwrap();
    let status = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            std::thread::current().name().unwrap(),
            "--nocapture",
        ])
        .current_dir(&home)
        .env_clear()
        .env(CHILD, &home)
        .env("HOME", &home)
        .env("ZDOTDIR", &home)
        .env("TMPDIR", &home)
        .env("FLYENV_DATA_ROOT", home.join("legacy"))
        .env("PATH", "/usr/bin:/bin")
        .status()
        .unwrap();
    assert!(status.success());
    assert_eq!(fs::read(home.join(".passed")).unwrap(), b"ok");
}

fn call(app: &AppContext, op: &str, body: Value) -> flyenv_shared::Result<Value> {
    let reply = app.request(&format!("application.{op}"), &body.to_string())?;
    Ok(serde_json::from_str(&reply).unwrap())
}

fn read(app: &AppContext) -> Value {
    call(app, "commandEnvironment", json!({})).unwrap()
}

fn program(root: &Path, banner: &str) -> PathBuf {
    let bin = root.join("bin/nginx");
    fs::create_dir_all(bin.parent().unwrap()).unwrap();
    fs::write(
        &bin,
        format!(
            r#"#!/bin/sh
if [ "$1" = --which ]; then
    cd "$(/usr/bin/dirname "$0")" && pwd -P
else
    echo '{banner}'
fi
"#
        ),
    )
    .unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    bin
}

fn scan(app: &AppContext, dir: &Path) -> Value {
    let report = call(
        app,
        "installed",
        json!({"mode":"refresh","targets":[{"module":"nginx","dirs":[dir]}]}),
    )
    .unwrap();
    assert_eq!(report[0]["state"], "ready");
    report
}

fn path(state: &Value, bin: &Path, enabled: bool) -> Value {
    json!({"module":"nginx", "bin":bin, "enabled":enabled,
           "revision":state["revision"], "confirmed":false})
}

fn alias(state: &Value, bin: &Path, id: Option<&str>, name: Option<&str>) -> Value {
    json!({"module":"nginx", "bin":bin, "id":id, "name":name,
           "revision":state["revision"], "confirmed":false})
}

#[test]
fn isolated_commands_survive_switch_reopen_and_alias_rename() {
    private_home(|home| {
        for file in [".bashrc", ".zshrc"] {
            fs::write(home.join(file), "keep").unwrap();
        }
        let root = home.join("app");
        let owner = root.join("command-env");
        let slot = owner.join("env/nginx");
        let app = AppContext::open(root.clone()).unwrap();
        let first = program(&home.join("custom/first"), "nginx/1.20.1");
        let second = program(&home.join("custom/second"), "nginx/1.20.1");
        let empty = read(&app);
        assert_eq!(empty["isolated"], true);
        assert!(!owner.exists());
        scan(&app, &home.join("custom"));
        let active = call(&app, "setCommandPath", path(&empty, &first, true)).unwrap();
        assert_eq!(active["managed"], json!([first]));
        assert_eq!(slot.join("bin/nginx").canonicalize().unwrap(), first);
        let add = alias(&active, &first, None, Some("web-a"));
        let added = call(&app, "changeAlias", add.clone()).unwrap();
        let id = added["aliases"][0]["id"].as_str().unwrap();
        assert_eq!(id.len(), 8);
        let old = owner.join("alias/web-a");
        assert_eq!(app.alias_for_reveal(id).unwrap(), old);
        assert_eq!(call(&app, "changeAlias", add).unwrap_err().code, "conflict");
        let switch = path(&added, &second, true);
        let changed = call(&app, "setCommandPath", switch.clone()).unwrap();
        assert_eq!(changed["managed"], json!([second]));
        assert_eq!(
            call(&app, "setCommandPath", switch).unwrap_err().code,
            "conflict"
        );
        assert!(call(&app, "setCommandPath", path(&changed, &first, false)).is_err());
        assert_eq!(slot.join("bin/nginx").canonicalize().unwrap(), second);
        let edit = alias(&changed, &first, Some(id), Some("web-old"));
        let renamed = call(&app, "changeAlias", edit).unwrap();
        let wrapper = owner.join("alias/web-old");
        assert!(!old.exists());
        assert_eq!(
            renamed["aliases"],
            json!([{"id":id,"bin":first,"name":"web-old","path":wrapper}])
        );
        app.shutdown().unwrap();
        drop(app);

        let app = AppContext::open(root).unwrap();
        let saved = read(&app);
        for key in ["managed", "aliases", "revision"] {
            assert_eq!(saved[key], renamed[key]);
        }
        assert_eq!(app.alias_for_reveal(id).unwrap(), wrapper);
        // Resolve two installations with identical version banners in fresh
        // shells. The alias still targets the first after the slot switches.
        for (shell, file) in [("/bin/bash", ".bashrc"), ("/bin/zsh", ".zshrc")] {
            let output = Command::new(shell)
                .env("PATH", home.join("empty-path"))
                .args([
                    "-fc",
                    r#"source "$1" && nginx --which && web-old --which"#,
                    "test",
                ])
                .arg(owner.join("profiles").join(file))
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
            let expected = [second.parent().unwrap(), first.parent().unwrap()];
            let stdout = String::from_utf8(output.stdout).unwrap();
            assert_eq!(stdout.lines().map(Path::new).collect::<Vec<_>>(), expected);
        }
        let delete = alias(&saved, &first, Some(id), None);
        assert!(call(&app, "changeAlias", delete.clone()).is_err());
        scan(&app, &home.join("custom"));
        let removed = call(&app, "changeAlias", delete).unwrap();
        assert_eq!(removed["aliases"], json!([]));
        assert!(app.alias_for_reveal(id).is_err() && !wrapper.exists());
        let off = call(&app, "setCommandPath", path(&removed, &second, false)).unwrap();
        assert_eq!(off["managed"], json!([]));
        assert!(!slot.is_symlink());
        for file in [".bashrc", ".zshrc"] {
            let text = fs::read_to_string(owner.join("profiles").join(file)).unwrap();
            assert_eq!(text.matches("export PATH=").count(), 1);
            assert!(text.contains("command-env/alias") && !text.contains("/env/nginx"));
            assert_eq!(fs::read(home.join(file)).unwrap(), b"keep");
        }
    });
}

#[test]
fn only_verified_rows_and_registered_aliases_authorize_operations() {
    private_home(|home| {
        let app = AppContext::open(home.join("app")).unwrap();
        let owner = home.join("app/command-env");
        let dir = home.join("custom");
        let one = program(&dir.join("one"), "nginx/1.27.1");
        let two = program(&dir.join("two"), "nginx/1.27.2");
        let invalid = program(&dir.join("bad"), "unexpected");
        let external = program(&home.join("external"), "nginx/1.27.3");
        let report = scan(&app, &dir);
        assert!(
            report[0]["issues"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["bin"] == json!(invalid))
        );
        let state = read(&app);
        for bin in [&invalid, &external] {
            assert!(call(&app, "setCommandPath", path(&state, bin, true)).is_err());
            assert!(call(&app, "changeAlias", alias(&state, bin, None, Some("x"))).is_err());
        }
        let mut forged = path(&state, &one, true);
        forged["installDir"] = json!(home);
        assert_eq!(
            call(&app, "setCommandPath", forged).unwrap_err().code,
            "argument"
        );
        let mut forged = alias(&state, &one, None, Some("x"));
        forged["command"] = json!(external);
        assert_eq!(
            call(&app, "changeAlias", forged).unwrap_err().code,
            "argument"
        );
        assert!(!owner.exists());
        let saved = call(
            &app,
            "changeAlias",
            alias(&state, &one, None, Some("first")),
        )
        .unwrap();
        let id = saved["aliases"][0]["id"].as_str().unwrap();
        let wrapper = owner.join("alias/first");
        let script = fs::read(&wrapper).unwrap();
        let foreign = owner.join("alias/user");
        fs::write(&foreign, b"untouched").unwrap();
        for bad in [
            alias(&saved, &two, Some(id), None),
            alias(&saved, &two, None, Some("first")),
            alias(&saved, &one, Some("missing"), Some("other")),
            alias(&saved, &one, Some(id), Some("user")),
            alias(&saved, &one, Some(id), Some("../outside")),
        ] {
            assert!(call(&app, "changeAlias", bad).is_err());
        }
        fs::write(&two, "#!/bin/sh\necho changed\n").unwrap();
        assert!(call(&app, "setCommandPath", path(&saved, &two, true)).is_err());
        assert!(
            call(
                &app,
                "changeAlias",
                alias(&saved, &two, None, Some("second"))
            )
            .is_err()
        );
        assert_eq!(read(&app)["revision"], saved["revision"]);
        assert_eq!(fs::read(&wrapper).unwrap(), script);
        assert!(!owner.join("env/nginx").is_symlink() && !owner.join("outside").exists());
        assert!(app.alias_for_reveal("user").is_err());
        fs::remove_file(&wrapper).unwrap();
        symlink(&foreign, &wrapper).unwrap();
        assert!(app.alias_for_reveal(id).is_err());
        assert!(call(&app, "changeAlias", alias(&saved, &one, Some(id), None)).is_err());
        assert!(wrapper.is_symlink());
        assert_eq!(fs::read(&foreign).unwrap(), b"untouched");
    });
}

#[test]
fn default_root_requires_consent_and_repair_preserves_the_committed_slot() {
    private_home(|home| {
        let root = flyenv_application::data_dir().unwrap();
        assert!(root.starts_with(home));
        let owner = root.join("command-env");
        let bash = home.join(".bashrc");
        let zsh = home.join(".zshrc");
        fs::create_dir(&bash).unwrap();
        fs::write(&zsh, "export EDITOR=nano\n").unwrap();
        let app = AppContext::open(root).unwrap();
        let bin = program(&home.join("custom/one"), "nginx/1.21.3");
        scan(&app, &home.join("custom"));
        let empty = read(&app);
        assert_eq!(empty["isolated"], false);
        let mut choose = path(&empty, &bin, true);
        for (op, body) in [
            ("setCommandPath", choose.clone()),
            ("changeAlias", alias(&empty, &bin, None, Some("web"))),
            (
                "repairProfiles",
                json!({"revision":empty["revision"],"confirmed":false}),
            ),
        ] {
            assert_eq!(call(&app, op, body).unwrap_err().code, "shellPermission");
        }
        assert!(!owner.exists());
        assert_eq!(fs::read(&zsh).unwrap(), b"export EDITOR=nano\n");
        choose["confirmed"] = json!(true);
        let partial = call(&app, "setCommandPath", choose).unwrap();
        assert_eq!(partial["managed"], json!([bin]));
        assert_eq!(partial["completed"], json!([".zshrc"]));
        assert_eq!(partial["failures"].as_array().unwrap().len(), 1);
        assert!(partial["failures"][0].as_str().unwrap().contains(".bashrc"));
        drop(app);
        let app = AppContext::open(flyenv_application::data_dir().unwrap()).unwrap();
        let reopened = read(&app);
        assert_eq!(reopened["failures"], partial["failures"]);
        assert_eq!(reopened["completed"], partial["completed"]);
        let slot = owner.join("env/nginx");
        let inode = slot.symlink_metadata().unwrap().ino();
        let previous = fs::read_to_string(&zsh).unwrap();
        assert!(
            previous.starts_with("export EDITOR=nano\n") && previous.contains("/env/nginx/bin")
        );
        fs::remove_dir(&bash).unwrap();
        fs::write(&bash, "export EDITOR=vim\n").unwrap();
        let retry = json!({"revision":partial["revision"],"confirmed":true});
        let repaired = call(&app, "repairProfiles", retry).unwrap();
        assert_eq!(repaired["failures"], json!([]));
        assert_eq!(repaired["completed"], json!([".bashrc", ".zshrc"]));
        assert_eq!(repaired["revision"], partial["revision"]);
        assert_eq!(slot.symlink_metadata().unwrap().ino(), inode);
        assert_eq!(fs::read_to_string(&zsh).unwrap(), previous);
        assert_eq!(
            fs::read_to_string(&bash).unwrap(),
            previous.replacen("nano", "vim", 1)
        );
    });
}
