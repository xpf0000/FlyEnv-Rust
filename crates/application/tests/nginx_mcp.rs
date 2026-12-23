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
                    assert!(prompt["detail"].as_str().unwrap().contains("flag: nginx"));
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
    if std::env::var_os("FLYENV_NGINX_MCP_CHILD").is_some() {
        assert_eq!(
            std::env::var_os("HOME"),
            std::env::var_os("FLYENV_NGINX_MCP_CHILD")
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
        .env("FLYENV_NGINX_MCP_CHILD", &home)
        .env("PATH", "/usr/bin:/bin")
        .env(
            "FLYENV_TEST_NGINX_BINS",
            std::env::var_os("FLYENV_TEST_NGINX_BINS").unwrap(),
        )
        .status()
        .unwrap();
    assert!(result.success());
    true
}
#[test]
#[ignore = "FLYENV_TEST_NGINX_BINS must list two different installed nginx versions"]
fn nginx_mcp_versions() {
    if isolated_child("nginx_mcp_versions") {
        return;
    }
    let bins: Vec<_> = std::env::split_paths(&std::env::var_os("FLYENV_TEST_NGINX_BINS").unwrap())
        .map(|p| p.canonicalize().unwrap())
        .collect();
    assert_eq!(bins.len(), 2);
    let dirs: Vec<_> = bins.iter().map(|p| p.parent().unwrap()).collect();
    let c = Client::new();
    c.api(
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":"nginx","dirs":dirs}]}),
    );
    let prefs = json!({"selected":bins[1],"dirs":dirs,"notes":{}});
    c.api("nginxPreferences.save", prefs.clone());
    let list = c.call("list_services", json!({"flags":["nginx"]}), false);
    let rows = list["nginx"]["versions"].as_array().unwrap();
    let config = c.root.join("nginx/common/conf/nginx.conf");
    let logs = c.root.join("nginx/common/logs");
    let mut targets = Vec::new();
    for bin in &bins {
        let row = rows.iter().find(|r| r["bin"] == json!(bin)).unwrap();
        let target = json!({"flag":"nginx","version":row["version"]});
        let info = c.call("get_service_exec_info", target.clone(), false);
        assert_eq!(info["bin"], json!(bin));
        assert_eq!(info["configFiles"][0]["path"], json!(config));
        assert_eq!(info["logFiles"][0]["path"], json!(logs.join("error.log")));
        assert_eq!(info["logFiles"][1]["path"], json!(logs.join("access.log")));
        targets.push(target);
    }
    assert_ne!(targets[0], targets[1]);
    let original = fs::read(&config).unwrap();
    fs::write(&config, "flyenv_invalid on;").unwrap();
    c.call("start_service", targets[0].clone(), true);
    assert!(c.api("nginx.status", json!({}))["pid"].is_null());
    assert_eq!(c.api("nginxPreferences.get", json!({})), prefs);
    let listener = bind();
    let addr = listener.local_addr().unwrap();
    let upstream = bind();
    let server = format!(
        "http {{\n server {{ listen {addr}; location / {{ proxy_pass http://{}; }} }}",
        upstream.local_addr().unwrap()
    );
    let text = String::from_utf8(original).unwrap();
    fs::write(&config, text.replacen("http {", &server, 1)).unwrap();
    drop(listener);
    let mut previous = Value::Null;
    for (op, n, same) in [
        ("start_service", 0, false),
        ("start_service", 0, true),
        ("start_service", 1, false),
        ("stop_service", 0, true),
        ("restart_service", 1, false),
    ] {
        c.call(op, targets[n].clone(), false);
        let active = if op == "stop_service" { 1 } else { n };
        let state = c.api("nginx.status", json!({}));
        let pid = &state["pid"];
        assert_eq!(state["bin"], json!(bins[active]));
        assert!(pid.is_number());
        assert_eq!(pid == &previous, same);
        assert_eq!(
            c.api("nginxPreferences.get", json!({}))["selected"],
            json!(bins[active])
        );
        let status = c.call("service_status", targets[active].clone(), false);
        assert_eq!(
            status["runningVersions"],
            json!([targets[active]["version"]])
        );
        assert_eq!(
            fs::read_to_string(logs.join("nginx.pid")).unwrap().trim(),
            pid.to_string()
        );
        println!(
            "{op} {} active {} pid {pid}",
            targets[n]["version"], targets[active]["version"]
        );
        previous = pid.clone();
    }
    // A failed stop must not start the other master or persist its version.
    let mut client = TcpStream::connect(addr).unwrap();
    write!(client, "GET / HTTP/1.0\r\nHost: localhost\r\n\r\n").unwrap();
    upstream.set_nonblocking(true).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    let held = loop {
        match upstream.accept() {
            Ok((stream, _)) => break stream,
            Err(err)
                if err.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline =>
            {
                std::thread::sleep(Duration::from_millis(20))
            }
            Err(err) => panic!("proxy connection: {err}"),
        }
    };
    let failure = c.call("start_service", targets[0].clone(), true);
    assert!(
        failure.to_string().contains("Waiting for active Nginx"),
        "{failure}"
    );
    let stopping = c.api("nginx.status", json!({}));
    assert_eq!(stopping["pid"], previous);
    assert_eq!(stopping["state"], "stopping");
    assert_eq!(
        c.api("nginxPreferences.get", json!({}))["selected"],
        json!(bins[1])
    );
    drop(held);
    drop(client);
    let deadline = Instant::now() + Duration::from_secs(5);
    while c.api("nginx.status", json!({}))["pid"].is_number() {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(30));
    }
    c.call("start_service", targets[1].clone(), false);
    c.call("stop_service", targets[1].clone(), false);
    assert!(c.api("nginx.status", json!({}))["pid"].is_null());
    assert!(!logs.join("nginx.pid").exists());
}
