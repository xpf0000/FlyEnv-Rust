#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

fn call(app: &AppContext, m: &str, op: &str, args: Value) -> flyenv_shared::Result<Value> {
    let raw = app.request(&format!("{m}.ext.{op}"), &args.to_string())?;
    Ok(serde_json::from_str(&raw).unwrap())
}
fn add(app: &AppContext, m: &str, path: &Path, confirm: bool) -> flyenv_shared::Result<Value> {
    let list = call(app, m, "projects", json!({}))?;
    let p = json!({"id":"","path":path,"comment":"test","isService":false,
        "binVersion":"","binBin":"","binPath":"","runCommand":"","runFile":"",
        "commandType":"command","projectPort":3200,"configPath":[],"logPath":[],
        "pidPath":"","isSudo":false,"envVarType":"none","envVar":"","envFile":"","runInTerminal":false});
    let mut args = json!({"revision":list["revision"],"project":p});
    if confirm {
        args["shellDirectory"] = json!(path);
    }
    call(app, m, "saveProject", args)
}
fn remove(app: &AppContext, m: &str, record: &Value) {
    call(
        app,
        m,
        "removeProject",
        json!({"revision":record["revision"],"id":record["items"][0]["id"]}),
    )
    .unwrap();
}

#[test]
fn profile_and_directory_grants_are_scoped_to_a_private_mac_home() {
    // Never load or modify the invoking user's profile, including in cargo test.
    let Some(probe) = std::env::var_os("FLYENV_PRIVATE_PROJECT_SHELL_CHILD") else {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        let home = base.join("private $HOME \"fixture\"");
        fs::create_dir(&home).unwrap();
        fs::write(home.join(".fixture"), b"private-test").unwrap();
        let status = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "profile_and_directory_grants_are_scoped_to_a_private_mac_home",
                "--nocapture",
            ])
            .env_clear()
            .env("HOME", &home)
            .env("TMPDIR", &base)
            .env("ZDOTDIR", &home)
            .env("FLYENV_PRIVATE_PROJECT_SHELL_CHILD", &home)
            .env("PATH", "/usr/bin:/bin")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    };
    let home = Path::new(&probe);
    assert!(home.starts_with("/private/var/folders") || home.starts_with("/private/tmp"));
    assert_eq!(fs::read(home.join(".fixture")).unwrap(), b"private-test");
    assert_eq!(std::env::var_os("HOME").unwrap(), probe);
    let root = flyenv_application::data_dir().unwrap();
    assert!(root.starts_with(home));
    let work = home.join("sample project");
    let nested = work.join("nested");
    let other = home.join("sibling");
    for dir in [&work, &nested, &other] {
        fs::create_dir_all(dir).unwrap();
        fs::write(
            dir.join(".flyenv"),
            "print -r -- \"$PWD\" >> \"$HOME/entered\"",
        )
        .unwrap();
    }
    let profile = home.join(".zshrc");
    let shell = root.join("project-shell");
    let list = shell.join("bin/.flyenv.dir");
    let app = AppContext::open(root.clone()).unwrap();
    let e = add(&app, "bun", &work, false).unwrap_err();
    assert_eq!(e.code, "shellPermission");
    assert_eq!(e.message, work.to_str().unwrap());
    assert!(!profile.exists() && !list.exists());
    let mixed = "# previous\r\n# keep\n";
    fs::write(&profile, mixed).unwrap();
    assert_eq!(add(&app, "bun", &work, true).unwrap_err().code, "encoding");
    assert_eq!(fs::read_to_string(&profile).unwrap(), mixed);
    assert_eq!(fs::read(&list).unwrap(), b"");
    fs::write(&profile, "# keep\n").unwrap();
    let first = add(&app, "bun", &work, true).unwrap();
    assert_eq!(fs::read_to_string(&list).unwrap(), work.to_str().unwrap());
    let text = fs::read_to_string(&profile).unwrap();
    assert!(text.starts_with("# keep\n"));
    assert_eq!(text.matches("source ").count(), 1);
    assert!(!home.join(".bashrc").exists());
    assert!(!home.join("entered").exists());
    let second = add(&app, "deno", &work, true).unwrap();
    assert_eq!(fs::read_to_string(&profile).unwrap(), text);
    let run = || {
        let status=Command::new("/bin/zsh").current_dir(&work).env_clear().env("HOME",home).env("ZDOTDIR",home)
          .env("PATH","/usr/bin:/bin").args(["-dfc","source \"$HOME/.zshrc\"; cd nested; cd \"$HOME/sibling\"; cd \"$HOME/sample project\"; :"]).status().unwrap();
        assert!(status.success());
    };
    run();
    let wanted = format!("{}\n", work.display()).repeat(2);
    assert_eq!(fs::read_to_string(home.join("entered")).unwrap(), wanted);
    for file in [&work.join(".flyenv"), &list] {
        fs::hard_link(file, home.join("alias")).unwrap();
        run();
        assert_eq!(fs::read_to_string(home.join("entered")).unwrap(), wanted);
        fs::remove_file(home.join("alias")).unwrap();
    }
    remove(&app, "bun", &first);
    drop(app);
    let app = AppContext::open(root.clone()).unwrap();
    assert_eq!(fs::read_to_string(&list).unwrap(), work.to_str().unwrap());
    fs::rename(&profile, home.join("backup")).unwrap();
    fs::create_dir(&profile).unwrap();
    assert!(add(&app, "node", &other, true).is_err());
    assert_eq!(
        call(&app, "node", "projects", json!({})).unwrap()["items"],
        json!([])
    );
    assert_eq!(fs::read_to_string(&list).unwrap(), work.to_str().unwrap());
    fs::remove_dir(&profile).unwrap();
    fs::rename(home.join("backup"), &profile).unwrap();
    remove(&app, "deno", &second);
    assert_eq!(fs::read(&list).unwrap(), b"");
    run();
    assert_eq!(fs::read_to_string(home.join("entered")).unwrap(), wanted);
    assert!(work.join(".flyenv").is_file() && profile.is_file());
    let record = add(&app, "bun", &work, true).unwrap();
    fs::rename(&profile, home.join("backup")).unwrap();
    fs::create_dir(&profile).unwrap();
    let moved = move_to(&app, &record, &other, &other).unwrap();
    assert!(moved["environmentError"].is_string());
    assert_eq!(moved["items"][0]["path"], json!(other));
    assert_eq!(fs::read(&list).unwrap(), b"");
    assert!(work.join(".flyenv").is_file());
}

#[test]
fn parallel_changes_reopen_and_corruption_preserve_unrelated_grants() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let data = root.join("app");
    let shell = data.join("project-shell");
    let list = shell.join("bin/.flyenv.dir");
    let ledger = shell.join("directories.json");
    let a = root.join("a");
    let b = root.join("b");
    let c = root.join("c");
    for path in [&a, &b, &c] {
        fs::create_dir(path).unwrap()
    }
    let app = AppContext::open(data.clone()).unwrap();
    assert_eq!(
        call(&app, "node", "projects", json!({})).unwrap()["items"],
        json!([])
    );
    assert!(!shell.exists());
    let (first, second) = std::thread::scope(|s| {
        let one = s.spawn(|| add(&app, "bun", &a, false).unwrap());
        let two = add(&app, "deno", &b, false).unwrap();
        (one.join().unwrap(), two)
    });
    let original = fs::read_to_string(&list).unwrap();
    assert_eq!(original.lines().count(), 2);
    for path in [&a, &b] {
        assert!(original.lines().any(|line| Path::new(line) == path))
    }
    drop(app);
    fs::remove_file(&list).unwrap();
    let app = AppContext::open(data).unwrap();
    call(&app, "deno", "projects", json!({})).unwrap();
    assert_eq!(fs::read_to_string(&list).unwrap(), original);
    let source = fs::read(&ledger).unwrap();
    fs::write(&ledger, "not JSON").unwrap();
    assert!(add(&app, "node", &c, false).is_err());
    assert_eq!(fs::read_to_string(&list).unwrap(), original);
    assert_eq!(fs::read_to_string(&ledger).unwrap(), "not JSON");
    let mut restored: Value = serde_json::from_slice(&source).unwrap();
    restored
        .as_array_mut()
        .unwrap()
        .push(json!({"path":c,"legacy":true,"owners":[]}));
    fs::write(&ledger, restored.to_string()).unwrap();
    let third = add(&app, "node", &c, false).unwrap();
    remove(&app, "node", &third);
    remove(&app, "deno", &second);
    remove(&app, "bun", &first);
    assert_eq!(fs::read_to_string(list).unwrap(), c.to_str().unwrap());
}

fn move_to(
    app: &AppContext,
    record: &Value,
    target: &Path,
    confirmation: &Path,
) -> flyenv_shared::Result<Value> {
    let mut p = record["items"][0].clone();
    p["path"] = json!(target);
    call(
        app,
        "bun",
        "saveProject",
        json!({"project":p,"revision":record["revision"],"fullEdit":true,"shellDirectory":confirmation}),
    )
}

#[test]
fn moving_a_project_revokes_only_its_old_reference_even_if_the_new_file_fails() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let data = root.join("app");
    let list = data.join("project-shell/bin/.flyenv.dir");
    let a = root.join("a");
    let b = root.join("b");
    let c = root.join("c");
    for dir in [&a, &b, &c] {
        fs::create_dir(dir).unwrap();
    }
    let app = AppContext::open(data.clone()).unwrap();
    let row = add(&app, "bun", &a, false).unwrap();
    let other = add(&app, "deno", &a, false).unwrap();
    let moved = move_to(&app, &row, &b, &b).unwrap();
    assert_eq!(
        fs::read_to_string(&list).unwrap(),
        format!("{}\n{}", a.display(), b.display())
    );
    fs::create_dir(c.join(".flyenv")).unwrap();
    let failed = move_to(&app, &moved, &c, &c).unwrap();
    assert!(failed["environmentError"].is_string());
    assert_eq!(failed["items"][0]["path"], json!(c));
    assert_eq!(fs::read_to_string(&list).unwrap(), a.to_str().unwrap());
    assert!(a.join(".flyenv").is_file() && b.join(".flyenv").is_file());
    drop(app);
    let app = AppContext::open(data).unwrap();
    call(&app, "bun", "projects", json!({})).unwrap();
    assert_eq!(fs::read_to_string(&list).unwrap(), a.to_str().unwrap());
    remove(&app, "deno", &other);
    assert!(fs::read(&list).unwrap().is_empty());
}

#[test]
fn confirmation_must_match_the_resolved_directory_even_if_already_allowed() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let app = AppContext::open(root.join("app")).unwrap();
    let a = root.join("a");
    let b = root.join("b");
    for dir in [&a, &b] {
        fs::create_dir(dir).unwrap();
    }
    let registered = add(&app, "bun", &a, false).unwrap();
    add(&app, "deno", &b, false).unwrap();
    let link = root.join("link");
    std::os::unix::fs::symlink(&b, &link).unwrap();
    assert_eq!(
        move_to(&app, &registered, &link, &a).unwrap_err().code,
        "conflict"
    );
    assert_eq!(
        call(&app, "bun", "projects", json!({})).unwrap(),
        registered
    );
}
