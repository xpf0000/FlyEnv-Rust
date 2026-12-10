//! Opt-in normal module routes with actual MongoDB, Node and the upstream DbGate package.
#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    thread,
};

fn call(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}
fn select(app: &AppContext, id: &str, bin: &Path) {
    let dirs = [bin.parent().unwrap()];
    call(app, &format!("{id}.scan"), json!({"dirs":dirs}));
    call(
        app,
        &format!("{id}Preferences.save"),
        json!({"dirs":dirs,"notes":{},"selected":bin}),
    );
}
#[test]
#[ignore = "requires real mongod, Node and private npm installation"]
fn mongo_parent_only_opens_an_authenticated_loopback_dbgate_and_stops_both() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("app");
    let dir = flyenv_shared::managed::ManagedDirectory::open(&root, "dbgate").unwrap();
    dir.mark_initialized().unwrap();
    let package = dir.path.clone();
    fs::write(package.join("package.json"),r#"{"name":"private-panel","description":"keep this field","scripts":{"preinstall":"exit 31"},"overrides":{}}"#).unwrap();
    drop(dir);
    if let Some(cache) = std::env::var_os("FLYENV_TEST_DBGATE_CACHE") {
        let mut cp = Command::new("/bin/cp");
        #[cfg(target_os = "macos")]
        cp.arg("-c");
        assert!(
            cp.arg("-R")
                .arg(cache)
                .arg(package.join("npm-cache"))
                .status()
                .unwrap()
                .success()
        );
    }
    let bin = |key| {
        PathBuf::from(std::env::var_os(key).unwrap())
            .canonicalize()
            .unwrap()
    };
    let mongo = bin("FLYENV_TEST_MONGODB_8");
    let node = bin("FLYENV_TEST_NODE");
    let app = AppContext::open(root.clone()).unwrap();
    assert_eq!(
        app.request("mongodb.ext.dbGateOpen", "{}")
            .unwrap_err()
            .code,
        "mongoStopped"
    );
    select(&app, "mongodb", &mongo);
    let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let doc = call(&app, "mongodb.configRead", json!({}));
    call(
        &app,
        "mongodb.configSave",
        json!({"revision":doc["revision"],"text":format!("{}  port: {port}\n",doc["text"].as_str().unwrap())}),
    );
    let parent = call(&app, "mongodb.start", json!({"bin":mongo}));
    assert_eq!(
        app.request("mongodb.ext.dbGateOpen", "{}")
            .unwrap_err()
            .code,
        "nodeSelection"
    );
    select(&app, "node", &node);
    let blocked = TcpListener::bind((Ipv4Addr::LOCALHOST, 3000)).ok();
    let open = || call(&app, "mongodb.ext.dbGateOpen", json!({}));
    let (a, b) = thread::scope(|s| {
        let a = s.spawn(open);
        let b = open();
        (a.join().unwrap(), b)
    });
    assert!(a == b); // Do not print the secret-bearing response on a failed assertion.
    let status = call(&app, "mongodb.ext.dbGateStatus", json!({}));
    let panel = status["port"].as_u64().unwrap() as u16;
    let pid = status["pid"].as_u64().unwrap();
    println!("MongoDB {port}, DbGate {panel}, pid {pid}");
    if blocked.is_some() {
        assert_ne!(panel, 3000);
    }
    assert_eq!(
        package.metadata().unwrap().permissions().mode() & 0o777,
        0o700
    );
    for file in ["dbgate.start.out.log", "dbgate.start.error.log"] {
        assert_eq!(
            package
                .join("log")
                .join(file)
                .metadata()
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }
    let marker = fs::read_to_string(package.join("dbgate.credentials.json")).unwrap();
    let creds: Value = serde_json::from_str(&marker).unwrap();
    assert_eq!(
        package
            .join("dbgate.credentials.json")
            .metadata()
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    assert!(
        a["url"].as_str()
            == Some(&format!(
                "http://flyenv:{}@127.0.0.1:{panel}",
                creds["password"].as_str().unwrap()
            ))
    );
    // A user supplies the test connection to the upstream API, as in its New Connection dialog.
    // Only the fixture owns these database parameters; production DbGate has no injected profile.
    let script = r#"
import base64,http.client,json,os,pathlib,subprocess,sys
root,port,panel,mongosh,node=sys.argv[1:]
root=pathlib.Path(root)
creds=json.loads((root/'dbgate.credentials.json').read_text())
env=dict(HOME=str(root/'npm-home'),XDG_CONFIG_HOME=str(root/'npm-home'),MONGOSH_DISABLE_TELEMETRY='1',PATH='/usr/bin:/bin')
subprocess.run([node,mongosh,'--norc','--quiet',f'mongodb://127.0.0.1:{port}/panel_probe','--eval','db.proof.insertOne({_id:1});'],env=env,check=True,stdout=subprocess.DEVNULL,timeout=15)
auth=base64.b64encode((creds['login']+':'+creds['password']).encode()).decode()
conn=http.client.HTTPConnection('127.0.0.1',int(panel),timeout=25)
conn.request('POST','/config/get','{}',{'Authorization':'Basic '+auth,'Content-Type':'application/json'})
config=json.load(conn.getresponse())
assert config['allowShellConnection'] is False and config['allowShellScripting'] is False
conn=http.client.HTTPConnection('127.0.0.1',int(panel),timeout=25)
conn.request('POST','/connections/test',json.dumps({'connection':{'engine':'mongo@dbgate-plugin-mongo','server':'127.0.0.1','port':int(port),'useDatabaseUrl':True,'databaseUrl':f'mongodb://127.0.0.1:{port}'},'requestDbList':True}),{'Authorization':'Basic '+auth,'Content-Type':'application/json'})
res=conn.getresponse(); payload=json.load(res)
if res.status!=200 or 'panel_probe' not in json.dumps(payload):
    raise RuntimeError(str((res.status,payload)).replace(creds['password'],'[redacted]').replace(auth,'[redacted]')[:300])
print('Authenticated DbGate MongoDB driver found the fixture database',flush=True)
"#;
    let mongo_shell = std::env::var_os("FLYENV_TEST_MONGOSH").unwrap();
    assert!(
        Command::new("python3")
            .args(["-c", script])
            .arg(&package)
            .arg(port.to_string())
            .arg(panel.to_string())
            .arg(mongo_shell)
            .arg(&node)
            .status()
            .unwrap()
            .success()
    );
    let log = |name| fs::read_to_string(package.join("log").join(name)).unwrap_or_default();
    let mut unauth = TcpStream::connect((Ipv4Addr::LOCALHOST, panel)).unwrap();
    write!(
        unauth,
        "GET / HTTP/1.1\r\nHost: 127.0.0.1:{panel}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut response = String::new();
    BufReader::new(unauth).read_line(&mut response).unwrap();
    assert!(response.contains(" 401 "), "{response}");
    let owned = Command::new("/usr/sbin/lsof")
        .args([
            "-nP",
            "-a",
            "-p",
            &pid.to_string(),
            "-iTCP",
            "-sTCP:LISTEN",
            "-Fn",
        ])
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&owned.stdout)
            .lines()
            .filter(|l| l.starts_with('n'))
            .collect::<Vec<_>>(),
        [format!("n127.0.0.1:{panel}")]
    );
    for file in [
        "dbgate.start.out.log",
        "dbgate.start.error.log",
        "dbgate.log",
    ] {
        assert!(!log(file).contains(creds["password"].as_str().unwrap()));
    }
    assert_eq!(
        call(&app, "mongodb.ext.dbGateStop", json!({}))["phase"],
        "stopped"
    );
    assert_eq!(
        call(&app, "mongodb.status", json!({}))["pid"],
        parent["pid"]
    );
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, panel)).is_err());
    let occupied = (3000..3020)
        .filter_map(|port| TcpListener::bind((Ipv4Addr::LOCALHOST, port)).ok())
        .collect::<Vec<_>>();
    assert_eq!(
        app.request("mongodb.ext.dbGateOpen", "{}")
            .unwrap_err()
            .code,
        "inUse"
    );
    assert_eq!(
        call(&app, "mongodb.status", json!({}))["pid"],
        parent["pid"]
    );
    drop(occupied);
    let manifest: Value =
        serde_json::from_slice(&fs::read(package.join("package.json")).unwrap()).unwrap();
    assert_eq!(manifest["name"], "private-panel");
    assert_eq!(manifest["scripts"]["preinstall"], "exit 31");
    assert_eq!(manifest["overrides"]["dbgate-mysql-dumper"], "0.1.3");
    let warm = open();
    assert!(warm["url"] == a["url"]);
    call(&app, "mongodb.stop", json!({}));
    assert_eq!(
        call(&app, "mongodb.ext.dbGateStatus", json!({}))["phase"],
        "stopped"
    );
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, panel)).is_err());
    assert!(!package.join("dbgate.pid").exists());
    app.shutdown().unwrap();
}
