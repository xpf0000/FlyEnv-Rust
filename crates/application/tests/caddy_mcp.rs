#![cfg(target_os = "macos")]
#[path = "support/caddy.rs"]
mod caddy_fixture;
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::PathBuf,
    time::{Duration, Instant},
};
const VERSION: &str = "2.11.2";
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
                    let flag = args["flag"].as_str().unwrap();
                    assert!(
                        prompt["detail"]
                            .as_str()
                            .unwrap()
                            .contains(&format!("flag: {flag}"))
                    );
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
        self.call(name, json!({"flag":"caddy","version":VERSION}), false)
    }
}
impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.app.shutdown();
    }
}
// Discovery also inspects legacy roots below HOME, independently of AppContext.
fn isolated_child(name: &str) -> bool {
    if std::env::var_os("FLYENV_CADDY_MCP_CHILD").is_some() {
        assert_eq!(
            std::env::var_os("HOME"),
            std::env::var_os("FLYENV_CADDY_MCP_CHILD")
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
        .env("FLYENV_CADDY_MCP_CHILD", &home)
        .env("PATH", "/usr/bin:/bin")
        .env("FLYENV_CADDY_BIN", source().canonicalize().unwrap())
        .status()
        .unwrap();
    assert!(result.success());
    true
}
fn source() -> PathBuf {
    PathBuf::from(std::env::var_os("FLYENV_CADDY_BIN").unwrap())
}
#[test]
#[ignore = "Caddy 2.11.2 via FLYENV_CADDY_BIN"]
fn lifecycle() {
    if isolated_child("lifecycle") {
        return;
    }

    let c = Client::new();

    let dir = c.root.join("private-install");
    fs::create_dir(&dir).unwrap();
    let bin = dir.join("caddy");
    fs::copy(source(), &bin).unwrap();
    c.api("caddy.scan", json!({"dirs":[dir]}));
    c.api(
        "caddyPreferences.save",
        json!({"selected":bin,"dirs":[dir],"notes":{}}),
    );
    let list = c.call("list_services", json!({"flags":["caddy"]}), false);
    assert_eq!(list["caddy"]["versions"][0]["bin"], json!(bin));
    let info = c.selected("get_service_exec_info");
    assert_eq!(info["bin"], json!(bin));
    let owner = c.root.join("caddy");
    assert_eq!(
        info["configFiles"],
        json!(
            ["Caddyfile"].map(|name| json!({"name":name,"exists":false,"path":owner.join(name)}))
        )
    );
    assert_eq!(info["logFiles"][0]["path"], json!(owner.join("caddy.log")));
    let http = bind();

    let a = http.local_addr().unwrap();

    let current = c.api("caddy.configRead", json!({}));
    c.api(
        "caddy.configSave",
        json!({"revision":current["revision"],"text":caddy_fixture::http_site(&current, a.port())}),
    );
    drop(http);
    let mut last = Value::Null;
    for op in ["start_service", "restart_service"] {
        c.selected(op);
        assert_eq!(
            c.selected("service_status")["runningVersions"],
            json!([VERSION])
        );
        let pid = c.api("caddy.status", json!({}))["pid"].clone();
        assert!(pid.is_number() && pid != last);
        println!("pid={pid}, {a}");
        last = pid;
        let mut sock = TcpStream::connect(a).unwrap();
        sock.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        write!(
            sock,
            "GET / HTTP/1.1\r\nHost: {a}\r\nConnection: close\r\n\r\n"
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
    }
    c.selected("stop_service");
    assert_eq!(c.selected("service_status")["running"], false);
    assert!(TcpStream::connect(a).is_err());
}

#[test]
#[ignore = "FLYENV_CADDY_BIN points to a macOS FrankenPHP executable"]
fn frankenphp_site() {
    if isolated_child("frankenphp_site") {
        return;
    }
    let c = Client::new();
    let bin = source();
    let dir = bin.parent().unwrap();
    let rows = c.api("frankenphp.scan", json!({"dirs":[dir]}));
    let row = rows
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["bin"] == json!(bin))
        .unwrap();
    let version = &row["version"];
    let args = json!({"flag":"frankenphp","version":version});
    let invoke = |op| c.call(op, args.clone(), false);
    c.api(
        "frankenphpPreferences.save",
        json!({"selected":bin,"dirs":[dir],"notes":{}}),
    );
    let info = invoke("get_service_exec_info");
    assert_eq!(info["bin"], json!(bin));
    assert_eq!(info["configFiles"][0]["exists"], false);
    let config = c.api("frankenphp.configRead", json!({}));
    let owner = c.root.join("frankenphp");
    let original = fs::read(owner.join("Caddyfile.default")).unwrap();
    assert_eq!(original, config["text"].as_str().unwrap().as_bytes());
    assert!(!owner.join("www").exists());
    for bad in [
        json!({"text":"garbage","revision":config["revision"]}),
        json!({"text":"#stale","revision":"old"}),
    ] {
        assert!(
            c.app
                .request("frankenphp.configSave", &bad.to_string())
                .is_err()
        );
        assert_eq!(original, fs::read(owner.join("Caddyfile")).unwrap());
    }
    let document = c.root.join("project");
    fs::create_dir(&document).unwrap();
    fs::write(
        document.join("probe.php"),
        "<?php echo PHP_SAPI, '/', PHP_VERSION;",
    )
    .unwrap();
    let socket = bind();
    let addr = socket.local_addr().unwrap();
    let http = bind().local_addr().unwrap().port();
    drop(socket);
    let base = c.api("hosts.ext.sites", json!({}));
    let saved = c.api(
        "hosts.ext.saveSite",
        json!({"revision":base["revision"],"site":{
            "name":"local.test","alias":"alias.test","root":document,
            "httpPort":http,"httpsPort":0,"apachePort":0,"apacheHttpsPort":0,
            "useSsl":false,"cert":"","key":"","phpBin":null,"caddyPort":0,"caddyHttpsPort":0,
            "frankenphpPort":addr.port(),"frankenphpHttpsPort":0
        }}),
    );
    assert!(saved["applyError"].is_null(), "{saved}");
    let mut old = Value::Null;
    for action in ["start_service", "restart_service"] {
        invoke(action);
        let status = invoke("service_status");
        assert_eq!(status["runningVersions"], json!([version]));
        let pid = c.api("frankenphp.status", json!({}))["pid"].clone();
        assert!(pid.is_number() && pid != old);
        old = pid;
        let mut stream = TcpStream::connect(addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(6)))
            .unwrap();
        write!(
            stream,
            "GET /probe.php HTTP/1.0\r\nHost: alias.test\r\n\r\n"
        )
        .unwrap();
        let reply = std::io::read_to_string(stream).unwrap();
        let marker = format!("frankenphp/{}", row["components"]["php"].as_str().unwrap());
        assert!(reply.contains(&marker), "{reply}");
        println!("{action}: pid {old}, {addr} {marker}");
    }
    invoke("stop_service");
    assert!(TcpStream::connect(addr).is_err());
    let without_import = config["text"]
        .as_str()
        .unwrap()
        .split_once("import \"")
        .unwrap()
        .0;
    c.api(
        "frankenphp.configSave",
        json!({"text":without_import,"revision":config["revision"]}),
    );
    invoke("start_service");
    assert!(
        TcpStream::connect(addr).is_err(),
        "disabled import still served the registered site"
    );
    invoke("stop_service");
    assert_eq!(original, fs::read(owner.join("Caddyfile.default")).unwrap());
    assert!(
        invoke("get_service_exec_info")["logFiles"]
            .as_array()
            .unwrap()
            .len()
            >= 3
    );
}
