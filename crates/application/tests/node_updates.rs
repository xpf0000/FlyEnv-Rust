//! Real project registration, scoped loopback registry and application bridge.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

fn call(app: &AppContext, op: &str, args: &Value) -> Value {
    serde_json::from_str(
        &app.request(&format!("node.ext.{op}"), &args.to_string())
            .unwrap(),
    )
    .unwrap()
}

#[test]
fn suggestions_bind_exact_declarations_session_registration_and_file_identity() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    let root = base.join("project");
    fs::create_dir(&root).unwrap();
    let file = root.join("package.json");
    let original = r#"{"scripts":{"postinstall":"exit 4"},"dependencies":{"@org/same":"^3.0.0","other":"1.2.3"},"devDependencies":{"@org/same":"~1.0.0"},"optionalDependencies":{"optional":"1.0.0"},"peerDependencies":{"hidden":"1.0.0"},"packageManager":"pnpm@8.1.0","private":true,"extra":[{"z":42,"a":0}]}"#;
    fs::write(&file, original).unwrap();
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    server.set_nonblocking(true).unwrap();
    let host = server.local_addr().unwrap();
    let config = root.join(".npmrc");
    fs::write(
        &config,
        format!("registry=http://{host}/npm/\n@org:registry=http://{host}/private/\n"),
    )
    .unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let end = Arc::clone(&stop);
    let worker = thread::spawn(move || {
        let mut paths = vec![];
        while !end.load(Ordering::Acquire) {
            let Ok((mut socket, _)) = server.accept() else {
                thread::sleep(Duration::from_millis(5));
                continue;
            };
            socket.set_nonblocking(false).unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let req = BufReader::new(&socket)
                .lines()
                .map_while(|line| line.ok().filter(|s| !s.is_empty()))
                .collect::<Vec<_>>();
            assert!(
                !req.iter()
                    .any(|l| l.to_ascii_lowercase().starts_with("authorization:"))
            );
            paths.push(req[0].split_whitespace().nth(1).unwrap().to_string());
            let doc = r#"{"dist-tags":{"latest":"2.3.4"},"versions":{"2.3.4":{}}}"#;
            write!(socket, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{doc}",doc.len()).unwrap();
        }
        paths.sort();
        paths
    });
    let app = AppContext::open(base.join("home")).unwrap();
    let list = call(&app, "projects", &json!({}));
    let projects = call(
        &app,
        "saveProject",
        &json!({"revision":list["revision"],"project":{
            "id":"","comment":"package","path":root,"binBin":"","binPath":"","binVersion":"",
            "isService":false,"commandType":"command","runCommand":"","runFile":"",
            "projectPort":3000,"additionalProjectPorts":[],"configPath":[],"logPath":[],"pidPath":"",
            "isSudo":false,"envVarType":"none","envVar":"","envFile":"","runInTerminal":false
        }}),
    );
    let id = &projects["items"][0]["id"];
    let old = call(&app, "package", &json!({"id":id}));
    let closed = old["session"].clone();
    assert_eq!(
        call(&app, "releasePackage", &json!({"id":id,"session":closed})),
        true
    );
    let before = call(&app, "package", &json!({"id":id}));
    let session = &before["session"];
    let check = json!({"id":id,"revision":before["revision"],"session":session});
    let changes = call(&app, "packageJsonUpdate", &check);
    let late = json!({"id":id,"revision":old["revision"],"session":closed});
    assert_eq!(
        app.request("node.ext.packageJsonUpdate", &late.to_string())
            .unwrap_err()
            .code,
        "conflict"
    );
    stop.store(true, Ordering::Release);
    assert_eq!(
        worker.join().unwrap(),
        [
            "/npm/optional",
            "/npm/other",
            "/npm/pnpm",
            "/private/%40org%2Fsame"
        ]
    );
    assert_eq!(
        changes,
        json!([
            {"isDev":false,"name":"other","latest":"2.3.4"},
            {"isDev":true,"name":"@org/same","latest":"~2.3.4"}
        ])
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    let mut save = json!({"id":id,"revision":before["revision"],"session":session,"confirmed":true,"changes":[changes[1]]});
    let rejected = |v: &Value| {
        app.request("node.ext.savePackage", &v.to_string())
            .unwrap_err()
            .code
            .to_string()
    };
    for (key, value) in [
        ("confirmed", json!(false)),
        ("session", closed.clone()),
        ("path", json!("/other")),
        ("changes", json!([changes[1], changes[1]])),
    ] {
        let mut bad = save.clone();
        bad[key] = value;
        rejected(&bad);
    }
    for (key, value) in [("isDev", json!(false)), ("latest", json!("^99.1.0"))] {
        let mut bad = save.clone();
        bad["changes"][0][key] = value;
        assert_eq!(rejected(&bad), "selection");
    }
    fs::write(&config, "@org:registry=not-a-url\n").unwrap();
    assert!(
        app.request("node.ext.packageJsonUpdate", &check.to_string())
            .is_err()
    );
    let copy = base.join("hardlink");
    fs::hard_link(&file, &copy).unwrap();
    assert_eq!(rejected(&save), "ownership");
    fs::remove_file(copy).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    let after = call(&app, "savePackage", &save);
    assert_eq!(after["remaining"], json!([changes[0]]));
    assert_eq!(after["package"]["devDependencies"][0]["value"], "~2.3.4");
    let text = fs::read_to_string(&file).unwrap();
    assert!(text.starts_with("{\n  \"scripts\"") && text.ends_with("\n}"));
    assert!(text.find("\"z\": 42").unwrap() < text.find("\"a\": 0").unwrap());
    let actual: Value = serde_json::from_str(&text).unwrap();
    let mut expected: Value = serde_json::from_str(original).unwrap();
    expected["devDependencies"]["@org/same"] = json!("~2.3.4");
    assert_eq!(actual, expected);
    assert_eq!(rejected(&save), "conflict");
    save["changes"] = json!([changes[0]]);
    save["revision"] = after["package"]["revision"].clone();
    let replacement = base.join("replacement");
    fs::write(&replacement, &text).unwrap();
    fs::rename(replacement, &file).unwrap();
    assert_eq!(rejected(&save), "conflict");
    assert_eq!(
        call(&app, "releasePackage", &json!({"id":id,"session":closed})),
        false
    );
    assert_eq!(
        call(&app, "releasePackage", &json!({"id":id,"session":session})),
        true
    );
    assert_eq!(rejected(&save), "conflict");
    assert!(!root.join("package-lock.json").exists() && !root.join("node_modules").exists());
    app.shutdown().unwrap();
}
