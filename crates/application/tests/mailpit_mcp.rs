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
const VERSION: &str = "1.31.2";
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
                    assert!(prompt["detail"].as_str().unwrap().contains("flag: mailpit"));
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
        self.call(name, json!({"flag":"mailpit","version":VERSION}), false)
    }
}
impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.app.shutdown();
    }
}
// Discovery also inspects legacy roots below HOME, independently of AppContext.
fn isolated_child(name: &str) -> bool {
    if std::env::var_os("FLYENV_MAILPIT_MCP_CHILD").is_some() {
        assert_eq!(
            std::env::var_os("HOME"),
            std::env::var_os("FLYENV_MAILPIT_MCP_CHILD")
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
        .env("FLYENV_MAILPIT_MCP_CHILD", &home)
        .env("PATH", "/usr/bin:/bin")
        .env("FLYENV_MAILPIT_BIN", source().canonicalize().unwrap())
        .status()
        .unwrap();
    assert!(result.success());
    true
}
fn source() -> PathBuf {
    PathBuf::from(std::env::var_os("FLYENV_MAILPIT_BIN").unwrap())
}
#[test]
#[ignore = "Mailpit 1.31.2 via FLYENV_MAILPIT_BIN"]
fn lifecycle() {
    if isolated_child("lifecycle") {
        return;
    }

    let c = Client::new();

    let dir = c.root.join("private-install");
    fs::create_dir(&dir).unwrap();
    let bin = dir.join("mailpit");
    fs::copy(source(), &bin).unwrap();
    c.api("mailpit.scan", json!({"dirs":[dir]}));
    c.api(
        "mailpitPreferences.save",
        json!({"selected":bin,"dirs":[dir],"notes":{}}),
    );
    let list = c.call("list_services", json!({"flags":["mailpit"]}), false);
    assert_eq!(list["mailpit"]["versions"][0]["bin"], json!(bin));
    let info = c.selected("get_service_exec_info");
    assert_eq!(info["bin"], json!(bin));
    let owner = c.root.join("mailpit");
    assert_eq!(
        info["configFiles"],
        json!(
            ["mailpit.conf", "mailpit.conf.default"]
                .map(|name| json!({"name":name,"exists":true,"path":owner.join(name)}))
        )
    );
    assert_eq!(
        info["logFiles"][0]["path"],
        json!(owner.join("mailpit.log"))
    );
    let http = bind();
    let smtp = bind();
    let a = http.local_addr().unwrap();
    let b = smtp.local_addr().unwrap();
    let current = c.api("mailpit.configRead", json!({}));
    c.api("mailpit.configSave",json!({"revision":current["revision"],"text":format!("MP_UI_BIND_ADDR={a}\nMP_SMTP_BIND_ADDR={b}\n")}));
    drop((http, smtp));
    let mut last = Value::Null;
    for op in ["start_service", "restart_service"] {
        c.selected(op);
        assert_eq!(
            c.selected("service_status")["runningVersions"],
            json!([VERSION])
        );
        let pid = c.api("mailpit.status", json!({}))["pid"].clone();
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
    c.selected("stop_service");
    assert_eq!(c.selected("service_status")["running"], false);
    assert!(TcpStream::connect(a).is_err() && TcpStream::connect(b).is_err());
}
