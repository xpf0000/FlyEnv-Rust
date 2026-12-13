//! macOS PHP projects use a CLI from a verified FPM pair. Only disposable APFS
//! clones, isolated application data and loopback listeners are used.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

const CHILD: &str = "FLYENV_TEST_PHP_PROJECT_ROOT";
const INDEX: &str = r#"<?php
echo json_encode([PHP_SAPI, PHP_VERSION, PHP_BINARY, getmypid(), getcwd(), getenv("PROJECT_VALUE")]);
"#;
const SERVER: &str = r#"echo "project:$PROJECT_VALUE"
echo "error:$PROJECT_VALUE" >&2
exec php -n -S "127.0.0.1:$PROJECT_PORT""#;

fn call(app: &AppContext, method: &str, args: Value) -> Value {
    let raw = app
        .request(method, &args.to_string())
        .unwrap_or_else(|e| panic!("{method}: {e}"));
    serde_json::from_str(&raw).unwrap()
}

fn clone_binary(from: &Path, to: &Path) {
    fs::create_dir_all(to.parent().unwrap()).unwrap();
    assert!(from.is_file() && !to.exists());
    let status = Command::new("/bin/cp")
        .arg("-c")
        .arg(from)
        .arg(to)
        .status()
        .unwrap();
    assert!(status.success(), "Could not clone {}", from.display());
}

fn http(port: u16) -> Value {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)) {
            stream
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            stream
                .write_all(b"GET / HTTP/1.0\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                .unwrap();
            let mut reply = String::new();
            stream.read_to_string(&mut reply).unwrap();
            let (headers, body) = reply.split_once("\r\n\r\n").unwrap();
            assert!(headers.lines().next().unwrap().contains(" 200 "), "{reply}");
            return serde_json::from_str(body).unwrap_or_else(|e| panic!("{e}: {reply}"));
        }
        assert!(Instant::now() < deadline, "PHP did not serve port {port}");
        thread::sleep(Duration::from_millis(25));
    }
}

struct Site {
    path: PathBuf,
    cli: PathBuf,
    fpm: PathBuf,
    version: String,
    port: u16,
    value: String,
    id: Value,
}

impl Site {
    fn register(app: &AppContext, root: &Path, install: &Value, index: usize) -> Self {
        let cli = PathBuf::from(install["phpBin"].as_str().unwrap());
        let fpm = PathBuf::from(install["bin"].as_str().unwrap());
        let path = root.join(format!("site {index}"));
        fs::create_dir(&path).unwrap();
        fs::write(path.join(".flyenv"), "# keep me\n").unwrap();
        fs::write(path.join("project.ini"), "project=original\n").unwrap();
        fs::write(path.join("index.php"), INDEX).unwrap();
        let script = path.join("run server");
        fs::write(&script, format!("#!/bin/sh\n{SERVER}\n")).unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
        let port = TcpListener::bind(("127.0.0.1", 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let value = format!("site {index} = ok");
        let vars = format!("PROJECT_PORT={port}\nexport PROJECT_VALUE='{value}'\n");
        fs::write(path.join("server.env"), &vars).unwrap();
        let list = call(app, "php.ext.projects", json!({}));
        let mut request = json!({"revision":list["revision"],"project":{
            "id":"", "path":path, "comment":value, "binBin":fpm, "binVersion":"", "binPath":"",
            "isService":true, "projectPort":port, "additionalProjectPorts":[8081],
            "commandType":if index == 0 {"command"} else {"file"}, "runCommand":SERVER, "runFile":script,
            "envVarType":if index == 0 {"specify"} else {"file"}, "envVar":vars, "envFile":"server.env",
            "configPath":[{"name":"personal","path":"project.ini"}], "logPath":[],
            "pidPath":"", "isSudo":false, "runInTerminal":false
        }});
        assert!(
            app.request("php.ext.saveProject", &request.to_string())
                .is_err()
        );
        request["project"]["binBin"] = json!(cli);
        let saved = call(app, "php.ext.saveProject", request);
        assert!(saved["environmentError"].is_null(), "{saved}");
        let row = &saved["items"][0];
        assert_eq!(row["binVersion"], install["version"]);
        assert_eq!(row["binBin"], json!(cli));
        assert_eq!(row["additionalProjectPorts"], json!([8081]));
        let version = row["binVersion"].as_str().unwrap().to_owned();
        let id = row["id"].clone();
        let export = fs::read_to_string(path.join(".flyenv")).unwrap();
        assert!(export.starts_with("# keep me\n"));
        assert!(export.contains(cli.parent().unwrap().to_str().unwrap()));
        assert!(export.contains(&format!("#FlyEnv-ID-{}", id.as_str().unwrap())));
        Self {
            path,
            cli,
            fpm,
            version,
            port,
            value,
            id,
        }
    }

    fn target(&self) -> Value {
        json!({"id":self.id,"expectedPath":self.path})
    }

    fn check(&self, run: &Value) {
        assert_eq!(run["state"], "running", "{run}");
        assert_eq!(
            http(self.port),
            json!([
                "cli-server",
                self.version,
                self.cli,
                run["pid"],
                self.path,
                self.value
            ])
        );
    }

    fn closed(&self) {
        assert!(TcpStream::connect(("127.0.0.1", self.port)).is_err());
    }

    fn documents(&self, app: &AppContext) {
        let files = call(app, "php.ext.projectFiles", json!({"id":self.id}));
        let target = call(app, "php.ext.documentTarget", json!({"bin":self.fpm}));
        let php_ini = json!({"target":target["kind"]});
        let before = call(app, "php.configRead", php_ini.clone());
        let key = &files["configs"][0]["key"];
        let doc = call(app, "php.configRead", json!({"target":key}));
        assert_eq!(doc["path"], json!(self.path.join("project.ini")));
        assert_eq!(doc["text"], "project=original\n");
        let save = json!({"revision":doc["revision"], "text":"project=saved\n"});
        call(app, "php.configSave", save.clone());
        assert!(app.request("php.configSave", &save.to_string()).is_err());
        assert_eq!(call(app, "php.configRead", php_ini), before);
        let log = |kind: &Value| call(app, "php.logs", json!({"kind":kind}));
        for (index, tag) in ["project", "error"].into_iter().enumerate() {
            let record = log(&files["logs"][index]["key"]);
            let marker = format!("{tag}:{}", self.value);
            assert!(
                record["text"].as_str().unwrap().contains(&marker),
                "{record}"
            );
            assert!(
                !log(&target["logKind"])["text"]
                    .as_str()
                    .unwrap()
                    .contains(&marker)
            );
        }
        assert!(
            app.request("php.logs", &json!({"kind":key}).to_string())
                .is_err()
        );
    }
}

fn exercise(root: &Path) {
    let dirs = [root.join("php-a"), root.join("php-b")];
    let app = AppContext::open(root.join("data")).unwrap();
    let scan = call(
        &app,
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":"php","dirs":dirs}]}),
    );
    let items = scan[0]["items"].as_array().unwrap();
    let binding = |index: usize| {
        let dir = &dirs[index];
        let item = items
            .iter()
            .find(|item| item["bin"] == json!(dir.join("sbin/php-fpm")))
            .unwrap_or_else(|| panic!("Missing private FPM in {scan}"));
        assert_eq!(item["phpBin"], json!(dir.join("bin/php")));
        Site::register(&app, root, item, index)
    };
    let a = binding(0);
    let first = call(&app, "php.ext.projectStart", a.target());
    a.check(&first);
    let b = binding(1);
    assert_ne!(a.version, b.version);
    assert_eq!(
        call(&app, "php.ext.groupProjects", json!({}))
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let second = call(&app, "php.ext.projectStart", b.target());
    b.check(&second);
    assert_ne!(first["pid"], second["pid"]);
    let pool = call(&app, "php.startVersion", json!({"bin":a.fpm}));
    assert_eq!(pool["state"], "running");
    assert_ne!(pool["pid"], first["pid"]);
    a.documents(&app);
    b.documents(&app);
    let wrong = json!({"id":a.id,"expectedPath":b.path});
    assert_eq!(
        app.request("php.ext.projectStop", &wrong.to_string())
            .unwrap_err()
            .code,
        "superseded"
    );
    a.check(&first);
    let list = call(&app, "php.ext.projects", json!({}));
    let mut changed = list["items"][0].clone();
    assert_eq!(changed["id"], b.id);
    changed["comment"] = json!("note only");
    let edited = call(
        &app,
        "php.ext.saveProject",
        json!({"revision":list["revision"],"project":changed}),
    );
    b.check(&second);
    let stopped = call(&app, "php.ext.projectStop", a.target());
    assert!(stopped["pid"].is_null());
    a.closed();
    let fpm = call(&app, "php.ext.serviceStatuses", json!({}));
    assert!(
        fpm.as_array()
            .unwrap()
            .iter()
            .any(|state| state["pid"] == pool["pid"])
    );
    call(&app, "php.stopVersion", json!({"bin":a.fpm}));
    b.check(&second);

    // Replacing only the CLI must invalidate a binding, even if its FPM and path did not change.
    fs::rename(&a.cli, a.cli.with_extension("saved")).unwrap();
    clone_binary(&b.cli, &a.cli);
    assert!(
        app.request("php.ext.projectStart", &a.target().to_string())
            .is_err()
    );
    a.closed();
    let removed = call(
        &app,
        "php.ext.removeProject",
        json!({"revision":edited["revision"],"id":a.id}),
    );
    assert_eq!(removed["items"].as_array().unwrap().len(), 1);
    assert_eq!(fs::read_to_string(a.path.join("index.php")).unwrap(), INDEX);
    assert_eq!(
        fs::read_to_string(a.path.join("project.ini")).unwrap(),
        "project=saved\n"
    );
    assert!(
        app.request("php.ext.projectStart", &a.target().to_string())
            .is_err()
    );
    b.check(&second);
    app.shutdown().unwrap();
    b.closed();
    drop(app);
    let reopened = AppContext::open(root.join("data")).unwrap();
    assert_eq!(
        call(&reopened, "php.ext.projects", json!({}))["items"],
        removed["items"]
    );
    assert_eq!(
        call(&reopened, "php.ext.projectStatuses", json!({})),
        json!([])
    );
    reopened.shutdown().unwrap();
}

#[test]
#[ignore = "set FLYENV_TEST_FPMS to two distinct macOS sbin/php-fpm paths with companion bin/php"]
fn private_php_projects_use_verified_cli_and_leave_fpm_independent() {
    if let Some(value) = env::var_os(CHILD) {
        let root = Path::new(&value);
        assert_eq!(root.parent(), Some(Path::new("/private/tmp")));
        assert!(
            root.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("flyenv-phpj-")
        );
        assert_eq!(env::current_dir().unwrap(), root);
        assert_eq!(env::var_os("HOME").unwrap(), value);
        assert_eq!(fs::read(root.join(".fixture")).unwrap(), b"php-projects");
        exercise(root);
        return;
    }
    let temp = tempfile::Builder::new()
        .prefix("flyenv-phpj-")
        .tempdir_in("/tmp")
        .unwrap();
    let root = temp.path().canonicalize().unwrap();
    let fpms: Vec<_> = env::split_paths(&env::var_os("FLYENV_TEST_FPMS").unwrap()).collect();
    assert_eq!(fpms.len(), 2);
    for (bin, name) in fpms.iter().zip(["php-a", "php-b"]) {
        let prefix = bin.parent().unwrap().parent().unwrap();
        assert!(bin.is_absolute() && bin.ends_with("sbin/php-fpm"));
        for relative in ["sbin/php-fpm", "bin/php"] {
            clone_binary(
                &prefix.join(relative).canonicalize().unwrap(),
                &root.join(name).join(relative),
            );
        }
    }
    fs::write(root.join(".fixture"), "php-projects").unwrap();
    let status = Command::new(env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "private_php_projects_use_verified_cli_and_leave_fpm_independent",
            "--nocapture",
        ])
        .env_clear()
        .current_dir(&root)
        .env(CHILD, &root)
        .env("HOME", &root)
        .env("ZDOTDIR", &root)
        .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
        .env("TMPDIR", &root)
        .env("FLYENV_POC_HOME", root.join("data"))
        .env("FLYENV_DATA_ROOT", root.join("data"))
        .env("PHPRC", "/dev/null")
        .env("PHP_INI_SCAN_DIR", "")
        .status()
        .unwrap();
    assert!(status.success());
    assert!(!root.join(".zshrc").exists());
}
