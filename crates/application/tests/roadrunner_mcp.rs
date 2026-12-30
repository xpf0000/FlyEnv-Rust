//! Real MCP approval, runtime-only entries and default RoadRunner service on private loopback.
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
    fn new(setup: impl FnOnce(&std::path::Path)) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let socket = bind();
        let addr = socket.local_addr().unwrap();
        fs::write(
            root.join("mcp.json"),
            json!({"port":addr.port()}).to_string(),
        )
        .unwrap();
        setup(&root);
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
    fn call(&self, name: &str, args: Value, cancel: bool) -> Value {
        self.request(name, args, cancel, cancel)
    }
    fn request(&self, name: &str, args: Value, cancel: bool, expect_error: bool) -> Value {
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
                    assert!(
                        prompt["detail"]
                            .as_str()
                            .unwrap()
                            .contains(&format!("flag: {}", args["flag"].as_str().unwrap()))
                    );
                    assert_eq!(
                        self.api(
                            "mcp.ext.answerApproval",
                            json!({"id":prompt["id"],"answer":if cancel {"cancel"} else {"once"}})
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
                assert_eq!(result["isError"], expect_error, "{name}: {v}");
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
    if std::env::var_os("FLYENV_RR_MCP_CHILD").is_some() {
        assert_eq!(
            std::env::var_os("HOME"),
            std::env::var_os("FLYENV_RR_MCP_CHILD")
        );
        return false;
    }
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().canonicalize().unwrap();
    let result = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--include-ignored", "--exact", name, "--nocapture"])
        .env_clear()
        .env("HOME", &home)
        .env("CFFIXED_USER_HOME", &home)
        .env("FLYENV_RR_MCP_CHILD", &home)
        .env("PATH", "/usr/bin:/bin")
        .env(
            "FLYENV_RR_BIN",
            std::env::var_os("FLYENV_RR_BIN").unwrap_or_default(),
        )
        .status()
        .unwrap();
    assert!(result.success());
    true
}
#[test]
#[ignore = "requires FLYENV_RR_BIN and free loopback port 8080"]
fn roadrunner_mcp_approval_and_default_service() {
    if isolated_child("roadrunner_mcp_approval_and_default_service") {
        return;
    }
    let reservation = TcpListener::bind(("127.0.0.1", 8080)).unwrap();
    let c = Client::new(|root| {
        let owner = root.join("roadrunner");
        fs::create_dir_all(&owner).unwrap();
        fs::write(owner.join("initialized"), "").unwrap();
        let runtimes = root.join("runtime");
        fs::create_dir_all(&runtimes).unwrap();
        fs::copy(
            std::env::var_os("FLYENV_RR_BIN").unwrap(),
            runtimes.join("rr"),
        )
        .unwrap();
        fs::write(
            owner.join("preferences.json"),
            json!({
                "dirs":[runtimes],"selected":"","notes":{}
            })
            .to_string(),
        )
        .unwrap();
    });
    let owner = c.root.join("roadrunner");
    let dirs = [c.root.join("runtime")];
    c.api(
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":"roadrunner","dirs":dirs}]}),
    );
    let list = c.call("list_services", json!({"flags":["roadrunner"]}), false);
    let row = list["roadrunner"]["versions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["bin"] == json!(dirs[0].join("rr")))
        .unwrap();
    let args = json!({"flag":"roadrunner","version":row["version"]});
    let status = || c.call("service_status", json!({"flag":"roadrunner"}), false);
    let local = owner.join("roadrunner.pid");
    let global = c.root.join("pid/roadrunner.pid");
    c.call("start_service", args.clone(), true);
    assert!(!owner.join(".rr.yaml").exists());
    assert!(!local.exists() && !global.exists());
    assert_eq!(status()["running"], false);
    drop(reservation);
    assert_eq!(
        c.call("start_service", args.clone(), false),
        "roadrunner started"
    );
    assert_eq!(status()["running"], true);
    let template = include_str!("../../modules/interpreters/src/roadrunner.yaml");
    for file in [".rr.yaml", ".rr.yaml.default"] {
        assert_eq!(fs::read_to_string(owner.join(file)).unwrap(), template);
    }
    let first = fs::read_to_string(&local).unwrap();
    assert_eq!(fs::read_to_string(&global).unwrap(), first);
    {
        use std::io::Read;
        let mut http = TcpStream::connect(("127.0.0.1", 8080)).unwrap();
        http.set_read_timeout(Some(Duration::from_secs(4))).unwrap();
        write!(
            http,
            "GET /index.html HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut html = String::new();
        http.read_to_string(&mut html).unwrap();
        assert!(html.contains("200 OK") && html.contains("RoadRunner is running"));
    }
    c.call("stop_service", args.clone(), true);
    assert_eq!(fs::read_to_string(&local).unwrap(), first);
    assert_eq!(status()["running"], true);
    assert_eq!(
        c.call("restart_service", args.clone(), false),
        "roadrunner restarted"
    );
    assert_ne!(fs::read_to_string(&local).unwrap(), first);
    c.call("stop_service", args, false);
    assert_eq!(status()["running"], false);
    assert!(!local.exists() && !global.exists());
    assert!(TcpStream::connect(("127.0.0.1", 8080)).is_err());
}

#[test]
fn project_runtimes_have_separate_query_install_and_service_admission() {
    use std::os::unix::fs::PermissionsExt;
    if isolated_child("project_runtimes_have_separate_query_install_and_service_admission") {
        return;
    }
    let runtimes = [
        ("bun", "1.2.3"),
        ("deno", "deno 2.1.1"),
        ("perl", "This is perl 5 (v5.38.2)"),
        ("ruby", "ruby 3.3.1p0"),
    ];
    let c = Client::new(|root| {
        let tools = root.join("runtime tools");
        fs::create_dir_all(&tools).unwrap();
        for (flag, version) in runtimes {
            let exe = tools.join(flag);
            fs::write(&exe, format!("#!/bin/sh\necho '{version}'\n")).unwrap();
            fs::set_permissions(&exe, fs::Permissions::from_mode(0o700)).unwrap();
            let owner = root.join(flag);
            fs::create_dir_all(&owner).unwrap();
            fs::write(owner.join("initialized"), "").unwrap();
            fs::write(
                owner.join("preferences.json"),
                json!({
                    "dirs":[tools],"selected":"","notes":{}
                })
                .to_string(),
            )
            .unwrap();
        }
    });
    c.api(
        "mcp.ext.setToolsEnabled",
        json!({"names":["install_service"],"enabled":true}),
    );
    let flags = runtimes.map(|(flag, _)| flag);
    let list = c.call("list_services", json!({"flags":flags}), false);
    for flag in flags {
        let row = list[flag]["versions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["bin"] == json!(c.root.join("runtime tools").join(flag)))
            .unwrap();
        assert_eq!(row["run"], false);
        let args = json!({"flag":flag,"version":row["version"]});
        // Cancel before the backend can invoke any source or package manager.
        c.call("install_service", args.clone(), true);
        let result = c.request("start_service", args.clone(), false, true);
        assert!(
            result.as_str().unwrap().contains("not a lifecycle-managed"),
            "{result:?}"
        );
        assert_eq!(c.call("service_status", args, false)["running"], false);
    }
    let result = c.request("start_service", json!({"flag":"swoole-cli"}), false, true);
    assert!(result.as_str().unwrap().contains("no service provider"));
    c.request("service_status", json!({"flag":"erlang"}), false, true);
}
