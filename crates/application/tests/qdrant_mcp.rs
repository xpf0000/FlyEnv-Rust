//! Q8 through the production HTTP listener. Run with an isolated HOME, official
//! 1.18.3 server.tar.gz, qdrant and v0.2.13 web.zip in FLYENV_QDRANT_FIXTURES.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::PathBuf,
    time::{Duration, Instant},
};
const VERSION: &str = "1.18.3";
fn bind() -> TcpListener {
    TcpListener::bind(("127.0.0.1", 0)).unwrap()
}
struct Client {
    app: AppContext,
    root: PathBuf,
    addr: SocketAddr,
    token: String,
    _temp: tempfile::TempDir,
}
impl Client {
    fn api(&self, name: &str, args: Value) -> Value {
        serde_json::from_str(&self.app.request(name, &args.to_string()).unwrap()).unwrap()
    }
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let socket = bind();
        let addr = socket.local_addr().unwrap();
        fs::write(
            root.join("mcp.json"),
            json!({"port":addr.port()}).to_string(),
        )
        .unwrap();
        let app = AppContext::open(root.clone()).unwrap();
        let mut c = Self {
            app,
            root,
            addr,
            token: String::new(),
            _temp: temp,
        };
        c.token = c.api("mcp.ext.getConfig", json!({}))["token"]
            .as_str()
            .unwrap()
            .into();
        drop(socket);
        assert_eq!(c.api("mcp.ext.start", json!({}))["running"], true);
        c
    }
    fn call(&self, name: &str, args: Value, fail: bool) -> Value {
        let body=json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":name,"arguments":args}}).to_string();
        let mut s = TcpStream::connect(self.addr).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(180))).unwrap();
        write!(s,"POST /mcp HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nAccept: application/json, text/event-stream\r\nContent-Length: {}\r\n\r\n{body}",self.addr,self.token,body.len()).unwrap();
        if matches!(
            name,
            "start_service" | "restart_service" | "stop_service" | "install_service"
        ) {
            let until = Instant::now() + Duration::from_secs(5);
            loop {
                let p = self.api("mcp.ext.pendingApproval", json!({}));
                if let Some(prompt) = p.as_array().unwrap().first() {
                    assert_eq!(prompt["name"], name);
                    assert!(prompt["detail"].as_str().unwrap().contains("flag: qdrant"));
                    assert_eq!(
                        self.api(
                            "mcp.ext.answerApproval",
                            json!({"id":prompt["id"],"answer":"once"})
                        ),
                        true
                    );
                    break;
                }
                assert!(Instant::now() < until, "approval: {name}");
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        for l in BufReader::new(s).lines() {
            if let Some(data) = l.unwrap().strip_prefix("data: ") {
                let v: Value = serde_json::from_str(data).unwrap();
                let result = &v["result"];
                assert_eq!(result["isError"], fail, "{name}: {v}");
                let text = result["content"][0]["text"].as_str().unwrap();
                println!("{name} {}", text.chars().take(130).collect::<String>());
                return serde_json::from_str(text).unwrap_or_else(|_| json!(text));
            }
        }
        panic!("Missing MCP response to {name}")
    }
    fn selected(&self, name: &str) -> Value {
        self.call(name, json!({"flag":"qdrant","version":VERSION}), false)
    }
    fn files(&self, dir: &std::path::Path, exists: bool) {
        let config = self.selected("list_config_files");
        assert_eq!(
            config,
            json!(["config.yaml", "config.default.yaml"].map(
                |name| json!({"name":name,"exists":exists,"path":dir.join("config").join(name)})
            ))
        );
        let logs = self.selected("list_log_files");
        assert_eq!(logs,json!(["start-out.log","start-error.log"].map(|name|json!({"name":name,"exists":exists,"path":self.root.join(format!("qdrant/qdrant-{VERSION}-{name}"))}))));
        let info = self.selected("get_service_exec_info");
        assert_eq!(info["bin"], json!(dir.join("qdrant")));
        assert_eq!(info["configFiles"], config);
        assert_eq!(info["logFiles"], logs);
        let map = self.call(
            "get_managed_file_map",
            json!({"flag":"qdrant","version":VERSION,"scope":"service"}),
            false,
        );
        assert_eq!(map["files"]["config"], config);
        assert_eq!(map["files"]["log"], logs);
    }
    fn cache(&self) {
        self.selected("service_status");
        let cache = self.root.join("qdrant/cache");
        fs::create_dir_all(&cache).unwrap();
        fs::copy(
            source().join("web.zip"),
            cache.join("qdrant-web-ui-v0.2.13.zip"),
        )
        .unwrap();
    }
}
impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.app.shutdown();
    }
}
// Discovery also inspects legacy roots below HOME, independently of AppContext.
fn isolated_child(name: &str) -> bool {
    if std::env::var_os("FLYENV_QDRANT_MCP_CHILD").is_some() {
        assert_eq!(
            std::env::var_os("HOME"),
            std::env::var_os("FLYENV_QDRANT_MCP_CHILD")
        );
        return false;
    }
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().canonicalize().unwrap();
    let result = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", name, "--nocapture"])
        .env_clear()
        .env("HOME", &home)
        .env("CFFIXED_USER_HOME", &home)
        .env("FLYENV_QDRANT_MCP_CHILD", &home)
        .env("PATH", "/usr/bin:/bin")
        .env("FLYENV_QDRANT_FIXTURES", source().canonicalize().unwrap())
        .status()
        .unwrap();
    assert!(result.success());
    true
}
fn source() -> PathBuf {
    PathBuf::from(std::env::var_os("FLYENV_QDRANT_FIXTURES").unwrap())
}
#[test]
#[ignore = "official Qdrant 1.18.3 and dashboard ZIP"]
fn lifecycle() {
    if isolated_child("lifecycle") {
        return;
    }

    let c = Client::new();
    c.cache();
    let dir = c.root.join("private-install");
    fs::create_dir(&dir).unwrap();
    let bin = dir.join("qdrant");
    fs::copy(source().join("qdrant"), &bin).unwrap();
    c.api("qdrant.scan", json!({"dirs":[dir]}));
    c.api(
        "qdrantPreferences.save",
        json!({"selected":bin,"dirs":[dir],"notes":{}}),
    );
    let list = c.call("list_services", json!({"flags":["qdrant"]}), false);
    assert_eq!(list["qdrant"]["versions"].as_array().unwrap().len(), 1);
    assert_eq!(list["qdrant"]["versions"][0]["bin"], json!(bin));
    c.files(&dir, false);
    assert!(!dir.join("config").exists());
    let http = bind();
    let grpc = bind();
    let a = http.local_addr().unwrap();
    let b = grpc.local_addr().unwrap();
    let config = include_str!("../../modules/qdrant/src/template.yaml")
        .replace("host: 0.0.0.0", "host: 127.0.0.1")
        .replace("http_port: 6333", &format!("http_port: {}", a.port()))
        .replace("grpc_port: 6334", &format!("grpc_port: {}", b.port()))
        .replace("telemetry_disabled: false", "telemetry_disabled: true");
    fs::create_dir(dir.join("config")).unwrap();
    fs::write(dir.join("config/config.yaml"), config).unwrap();
    drop((http, grpc));
    let mut last = Value::Null;
    for op in ["start_service", "restart_service"] {
        c.selected(op);
        assert_eq!(
            c.selected("service_status")["runningVersions"],
            json!([VERSION])
        );
        let pid = c.api("qdrant.status", json!({}))["pid"].clone();
        assert!(pid.is_number() && pid != last);
        println!("pid={pid}, {a}, {b}");
        last = pid;
        let mut sock = TcpStream::connect(a).unwrap();
        sock.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        write!(
            sock,
            "GET /readyz HTTP/1.1\r\nHost: {a}\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        assert!(
            BufReader::new(sock)
                .lines()
                .next()
                .unwrap()
                .unwrap()
                .starts_with("HTTP/1.1 200 ")
        );
        TcpStream::connect(b).unwrap();
    }
    c.files(&dir, true);
    c.selected("stop_service");
    assert_eq!(c.selected("service_status")["running"], false);
    assert!(TcpStream::connect(a).is_err() && TcpStream::connect(b).is_err());
}

#[test]
#[ignore = "live catalog and GitHub digest, official archives"]
fn install() {
    if isolated_child("install") {
        return;
    }

    let c = Client::new();
    c.cache();
    c.api(
        "mcp.ext.setToolsEnabled",
        json!({"names":["install_service"],"enabled":true}),
    );
    let online = || {
        c.call("list_online_versions", json!({"flag":"qdrant"}), false)
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["version"] == VERSION)
            .unwrap()
            .clone()
    };
    assert_eq!(online()["installed"], false);
    let error = c.call(
        "install_service",
        json!({"flag":"qdrant","version":"99.99.99"}),
        true,
    );
    assert!(error.as_str().unwrap().contains("not found in online list"));
    fs::copy(
        source().join("server.tar.gz"),
        c.root.join(format!("qdrant/cache/qdrant-{VERSION}.tar.gz")),
    )
    .unwrap();
    let result = c.selected("install_service");
    assert_eq!(result["installed"], VERSION);
    let bin = c
        .root
        .join(format!("qdrant/packages/qdrant-{VERSION}/qdrant"));
    assert!(bin.is_file());
    assert_eq!(result["versions"][0]["bin"], json!(bin));
    assert_eq!(online()["installed"], true);
    assert_eq!(
        c.selected("service_status")["versions"][0]["bin"],
        json!(bin)
    );
}
