//! Opt-in macOS/Linux test. Uses two actual local Node executables and private TCP servers.
#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

fn call(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(&app.request(route, &args.to_string()).unwrap()).unwrap()
}
fn project(app: &AppContext, op: &str, args: Value) -> Value {
    call(app, &format!("node.ext.{op}"), args)
}
fn read_server(port: u16) -> Value {
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        if let Ok(mut conn) = TcpStream::connect(("127.0.0.1", port)) {
            conn.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
            conn.write_all(b"GET / HTTP/1.0\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                .unwrap();
            let mut reply = String::new();
            conn.read_to_string(&mut reply).unwrap();
            let (_, body) = reply.split_once("\r\n\r\n").unwrap();
            return serde_json::from_str(body).unwrap();
        }
        assert!(Instant::now() < until);
        std::thread::sleep(Duration::from_millis(15));
    }
}

#[test]
#[ignore = "requires FLYENV_TEST_NODE_A and FLYENV_TEST_NODE_B with two actual Node versions"]
fn two_foreground_projects_bind_distinct_runtimes_and_stop_independently() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let bins = ["FLYENV_TEST_NODE_A", "FLYENV_TEST_NODE_B"].map(|k| {
        PathBuf::from(std::env::var_os(k).unwrap())
            .canonicalize()
            .unwrap()
    });
    assert_ne!(bins[0], bins[1]);
    let app = AppContext::open(root.join("data")).unwrap();
    let dirs = bins.iter().map(|p| p.parent().unwrap()).collect::<Vec<_>>();
    let scan = call(
        &app,
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":"node","dirs":dirs}]}),
    );
    let mut versions = Vec::new();
    for bin in &bins {
        let row = scan[0]["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["bin"] == json!(bin))
            .unwrap();
        versions.push(row["version"].as_str().unwrap().to_owned());
    }
    let mut ids = Vec::new();
    let mut ports = Vec::new();
    let mut paths = Vec::new();
    for (i, bin) in bins.iter().enumerate() {
        let path = root.join(format!("project {i}"));
        fs::create_dir(&path).unwrap();
        let port = TcpListener::bind(("127.0.0.1", 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let vars = format!("PORT_TEST={port}\nexport PROJECT_VALUE='case {i} = ok'\n");
        fs::write(path.join("values.env"), &vars).unwrap();
        fs::write(path.join("app.js"),r#"const http=require("node:http");
http.createServer((_,res)=>res.end(JSON.stringify([process.pid,process.execPath,process.cwd(),process.env.PROJECT_VALUE]))).listen(Number(process.env.PORT_TEST),"127.0.0.1");"#).unwrap();
        let script = path.join("run server");
        fs::write(&script, b"#!/bin/sh\nexec node app.js\n").unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
        let before = project(&app, "projects", json!({}));
        let p = json!({"id":"","path":path,"comment":"","isService":true,"binBin":bin,"binVersion":"","binPath":"",
            "commandType":if i==0 {"command"} else {"file"},"runCommand":"exec node app.js","runFile":script,
            "projectPort":3000,"additionalProjectPorts":[],"configPath":[],"logPath":[],"pidPath":"",
            "isSudo":false,"envVarType":if i==0 {"specify"} else {"file"},"envVar":vars,"envFile":"values.env","runInTerminal":false});
        let saved = project(
            &app,
            "saveProject",
            json!({"revision":before["revision"],"project":p}),
        );
        let row = &saved["items"][0];
        assert_eq!(row["binVersion"], versions[i]);
        ids.push(json!({"id":row["id"]}));
        ports.push(port);
        paths.push(path);
    }
    let start = |i: usize| project(&app, "projectStart", ids[i].clone());
    let (a, b) = std::thread::scope(|s| {
        let a = s.spawn(|| start(0));
        let same = s.spawn(|| start(0));
        let b = start(1);
        let a = a.join().unwrap();
        assert_eq!(a, same.join().unwrap());
        (a, b)
    });
    for (i, run) in [a.clone(), b.clone()].iter().enumerate() {
        assert_eq!(run["state"], "running");
        assert_eq!(
            read_server(ports[i]),
            json!([run["pid"], bins[i], paths[i], format!("case {i} = ok")])
        );
    }
    let states = project(&app, "projectStatuses", json!({}));
    assert_eq!(states.as_array().unwrap().len(), 2);
    let list = project(&app, "projects", json!({}));
    let mut changed = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == ids[0]["id"])
        .unwrap()
        .clone();
    changed["envVar"] = json!(format!("PORT_TEST={}\nPROJECT_VALUE=edited", ports[0]));
    let save =
        |revision: &Value, row: &Value| json!({"revision":revision,"project":row,"fullEdit":true});
    assert!(
        app.request(
            "node.ext.saveProject",
            &save(&json!("old"), &changed).to_string()
        )
        .is_err()
    );
    let mut invalid = changed.clone();
    invalid["additionalProjectPorts"] = json!([3000]);
    assert!(
        app.request(
            "node.ext.saveProject",
            &save(&list["revision"], &invalid).to_string()
        )
        .is_err()
    );
    assert_eq!(read_server(ports[0])[0], a["pid"]);
    let edited = project(&app, "saveProject", save(&list["revision"], &changed));
    let restarted = read_server(ports[0]);
    assert_ne!(restarted[0], a["pid"]);
    assert_eq!(restarted[3], "edited");
    assert_eq!(read_server(ports[1])[0], b["pid"]);
    let stopped = project(&app, "projectStop", ids[0].clone());
    assert_eq!(stopped["state"], "stopped");
    assert!(TcpStream::connect(("127.0.0.1", ports[0])).is_err());
    assert_eq!(read_server(ports[1])[0], b["pid"]);
    fs::remove_file(paths[0].join("app.js")).unwrap();
    let _ = app.request("node.ext.projectStart", &ids[0].to_string());
    // A loaded host can report a live process before it reaches its entry point.
    let wait_for_failure = |id: &Value| {
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            let statuses = project(&app, "projectStatuses", json!({}));
            let row = statuses
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["id"] == id["id"])
                .unwrap();
            if row["state"] == "error" {
                assert!(row["pid"].is_null());
                return row["error"].as_str().unwrap().to_owned();
            }
            assert!(
                Instant::now() < until,
                "Failed process never reached error state: {row}"
            );
            std::thread::sleep(Duration::from_millis(15));
        }
    };
    wait_for_failure(&ids[0]);
    assert!(TcpStream::connect(("127.0.0.1", ports[0])).is_err());
    assert_eq!(read_server(ports[1])[0], b["pid"]);
    // The committed document and failed restart have separate outcomes.
    let mut bad = edited["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == ids[1]["id"])
        .unwrap()
        .clone();
    bad["runFile"] = json!("missing-file");
    // A known invalid launch must leave the healthy instance and record alone.
    assert!(
        app.request(
            "node.ext.saveProject",
            &save(&edited["revision"], &bad).to_string()
        )
        .is_err()
    );
    assert_eq!(read_server(ports[1])[0], b["pid"]);
    assert_eq!(project(&app, "projects", json!({})), edited);
    // A valid executable may still fail at runtime. Preserve the committed edit
    // and report the failed restart separately.
    let failing = paths[1].join("exit-17");
    fs::write(&failing, b"#!/bin/sh\nexit 17\n").unwrap();
    fs::set_permissions(&failing, fs::Permissions::from_mode(0o700)).unwrap();
    bad["runFile"] = json!(failing);
    let saved_bad = project(&app, "saveProject", save(&edited["revision"], &bad));
    assert!(TcpStream::connect(("127.0.0.1", ports[1])).is_err());
    let reason = wait_for_failure(&ids[1]);
    assert!(reason.contains("17"), "{reason}");
    assert_eq!(project(&app, "projects", json!({})), saved_bad);
    bad["runFile"] = json!(paths[1].join("run server"));
    let fixed = project(&app, "saveProject", save(&saved_bad["revision"], &bad));
    start(1);
    assert_eq!(read_server(ports[1])[1], json!(bins[1]));
    let remaining = project(
        &app,
        "removeProject",
        json!({"revision":fixed["revision"],"id":ids[1]["id"]}),
    );
    assert_eq!(remaining["items"].as_array().unwrap().len(), 1);
    assert!(TcpStream::connect(("127.0.0.1", ports[1])).is_err());
    fs::write(
        paths[0].join("app.js"),
        format!(
            "require('node:http').createServer((q,r)=>r.end('true')).listen({},'127.0.0.1')",
            ports[0]
        ),
    )
    .unwrap();
    start(0);
    assert_eq!(read_server(ports[0]), true);
    call(&app, "application.shutdown", json!({}));
    assert!(TcpStream::connect(("127.0.0.1", ports[0])).is_err());
    assert!(TcpStream::connect(("127.0.0.1", ports[1])).is_err());
    for path in paths {
        assert!(Path::new(&path.join("run server")).exists());
    }
    eprintln!(
        "Verified two real runtimes {versions:?}, private HTTP {ports:?} and both process exits"
    );
}
