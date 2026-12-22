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
        if matches!(name, "start_service" | "restart_service" | "stop_service") {
            let until = Instant::now() + Duration::from_secs(5);
            loop {
                let p = self.api("mcp.ext.pendingApproval", json!({}));
                if let Some(prompt) = p.as_array().unwrap().first() {
                    assert_eq!(prompt["name"], name);
                    assert!(prompt["detail"].as_str().unwrap().contains("flag: apache"));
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

                return serde_json::from_str(text).unwrap_or_else(|_| json!(text));
            }
        }
        panic!("Missing MCP response to {name}")
    }
}
impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.app.shutdown();
    }
}
// Discovery also inspects legacy roots below HOME, independently of AppContext.
fn isolated_child(name: &str) -> bool {
    if std::env::var_os("FLYENV_APACHE_MCP_CHILD").is_some() {
        assert_eq!(
            std::env::var_os("HOME"),
            std::env::var_os("FLYENV_APACHE_MCP_CHILD")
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
        .env("FLYENV_APACHE_MCP_CHILD", &home)
        .env("PATH", "/usr/bin:/bin")
        .env(
            "FLYENV_TEST_APACHE_BINS",
            std::env::var_os("FLYENV_TEST_APACHE_BINS").unwrap(),
        )
        .status()
        .unwrap();
    assert!(result.success());
    true
}
#[test]
#[ignore = "FLYENV_TEST_APACHE_BINS must list two different installed httpd versions"]
fn apache_mcp_versions() {
    if isolated_child("apache_mcp_versions") {
        return;
    }
    let bins: Vec<_> = std::env::split_paths(&std::env::var_os("FLYENV_TEST_APACHE_BINS").unwrap())
        .map(|p| p.canonicalize().unwrap())
        .collect();
    assert_eq!(bins.len(), 2);
    let dirs: Vec<_> = bins.iter().map(|p| p.parent().unwrap()).collect();
    let c = Client::new();
    c.api(
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":"apache","dirs":dirs}]}),
    );
    let mut paths = Vec::new();
    let socket = bind();
    let addr = socket.local_addr().unwrap();
    for bin in &bins {
        c.api(
            "apachePreferences.save",
            json!({"selected":bin,"dirs":dirs,"notes":{}}),
        );
        c.api("apache.start", json!({"bin":bin}));
        c.api("apache.stop", json!({}));
        let doc = c.api("apache.configRead", json!({}));
        if paths.is_empty() {
            c.api("apache.configSave",json!({"revision":doc["revision"],"text":format!("Listen {addr}\nLogLevel info\n")}));
        }
        paths.push(doc["path"].clone());
    }
    assert_ne!(paths[0], paths[1]);
    let mut prefs = c.api("apachePreferences.get", json!({}));
    assert_eq!(prefs["selected"], json!(bins[1]));
    let list = c.call("list_services", json!({"flags":["apache"]}), false);
    let rows = list["apache"]["versions"].as_array().unwrap();
    let mut targets = Vec::new();
    for (i, bin) in bins.iter().enumerate() {
        let row = rows.iter().find(|r| r["bin"] == json!(bin)).unwrap();
        let target = json!({"flag":"apache","version":row["version"]});
        let info = c.call("get_service_exec_info", target.clone(), false);
        assert_eq!(info["bin"], json!(bin));
        assert_eq!(info["configFiles"][0]["path"], paths[i]);
        let logs = c.root.join("apache/common/logs");
        assert_eq!(info["logFiles"][0]["path"], json!(logs.join("error_log")));
        assert_eq!(info["logFiles"][1]["path"], json!(logs.join("access_log")));
        println!(
            "{} {} config {} logs {}",
            bin.display(),
            row["version"],
            paths[i],
            logs.display()
        );
        targets.push(target);
    }
    assert_ne!(targets[0], targets[1]);
    let target = &targets[0];
    assert_eq!(c.api("apachePreferences.get", json!({})), prefs);
    c.call("start_service", target.clone(), true);
    assert!(c.api("apache.status", json!({}))["pid"].is_null());
    assert_eq!(c.api("apachePreferences.get", json!({})), prefs);
    drop(socket);
    // MCPTools.startServiceImpl persists current only after a successful single-instance start.
    prefs["selected"] = json!(bins[0]);
    let mut last = Value::Null;
    for op in ["start_service", "restart_service"] {
        c.call(op, target.clone(), false);
        let status = c.api("apache.status", json!({}));
        assert_eq!(status["bin"], json!(bins[0]));
        let pid = status["pid"].clone();
        assert!(pid.is_number() && pid != last);
        println!("{op} {pid} {addr}");
        last = pid;
        let state = c.call("service_status", target.clone(), false);
        assert_eq!(state["runningVersions"], json!([target["version"]]));
        let mut s = TcpStream::connect(addr).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        write!(s, "GET / HTTP/1.0\r\nHost: localhost\r\n\r\n").unwrap();
        assert!(
            BufReader::new(s)
                .lines()
                .next()
                .unwrap()
                .unwrap()
                .contains(" 200 ")
        );
        assert_eq!(c.api("apachePreferences.get", json!({})), prefs);
    }
    c.call("stop_service", target.clone(), false);
    assert!(TcpStream::connect(addr).is_err());
    assert!(c.api("apache.status", json!({}))["pid"].is_null());
    assert_eq!(c.api("apachePreferences.get", json!({})), prefs);
}
