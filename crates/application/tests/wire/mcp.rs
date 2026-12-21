//! Route samples from a disposable app, its own HTTP listener and a fixture
//! AI profile. The approval target cannot resolve to a real service.
use super::*;
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    process::Command,
    time::{Duration, Instant},
};

pub(super) fn samples() -> Value {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let home = root.join("fixture");
    fs::create_dir(&home).unwrap();
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "mcp::isolated", "--ignored"])
        .env_clear()
        .env("HOME", &home)
        .env("CFFIXED_USER_HOME", &home)
        .env("PATH", "/usr/bin:/bin")
        .env("FLYENV_POC_HOME", &root)
        .env("FLYENV_AI_CLI_FIXTURE", &home)
        .status()
        .unwrap();
    assert!(status.success());
    serde_json::from_slice(&fs::read(root.join("wire.json")).unwrap()).unwrap()
}

fn send(addr: SocketAddr, token: &str, method: &str, params: Value) -> TcpStream {
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(3)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let body = json!({"jsonrpc":"2.0","id":1,"method":method,"params":params}).to_string();
    write!(stream,"POST /mcp HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nAccept: application/json, text/event-stream\r\nContent-Length: {}\r\n\r\n{body}",body.len()).unwrap();
    stream
}

fn event(stream: TcpStream) -> Value {
    let mut lines = BufReader::new(stream).lines();
    assert!(lines.next().unwrap().unwrap().starts_with("HTTP/1.1 200 "));
    for line in lines {
        if let Some(data) = line.unwrap().strip_prefix("data: ") {
            let response: Value = serde_json::from_str(data).unwrap();
            assert_eq!(response["id"], 1);
            return response["result"].clone();
        }
    }
    panic!("Missing MCP result")
}

#[test]
#[ignore = "Run in an isolated child process"]
fn isolated() {
    let root = PathBuf::from(std::env::var_os("FLYENV_POC_HOME").unwrap());
    let home = root.join("fixture");
    for key in ["HOME", "CFFIXED_USER_HOME", "FLYENV_AI_CLI_FIXTURE"] {
        assert_eq!(PathBuf::from(std::env::var_os(key).unwrap()), home);
    }
    let socket = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = socket.local_addr().unwrap();
    fs::write(
        root.join("mcp.json"),
        json!({"port":addr.port()}).to_string(),
    )
    .unwrap();
    let app = AppContext::open(root.clone()).unwrap();
    let mut data = json!({});
    let request = |name: &str, args: &Value| -> Value {
        serde_json::from_str(
            &app.request(&format!("mcp.ext.{name}"), &args.to_string())
                .unwrap_or_else(|e| panic!("{name}: {e:?}")),
        )
        .unwrap()
    };
    let mut sample = |name: &str, args: Value| -> Value {
        let result = request(name, &args);
        data[name] = json!({"args":args,"result":result});
        result
    };
    let initial = sample("getConfig", json!({}));
    assert_eq!(initial["port"], addr.port());
    assert_eq!(initial["allowRemote"], false);
    assert_eq!(sample("status", json!({}))["running"], false);
    let tools = sample("listTools", json!({}));
    assert!(
        tools
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["name"] == "start_service" && t["risky"] == true)
    );
    let bridge = sample("getBridgePath", json!({}));
    let path = root.join("mcp/flyenv-mcp-stdio.mjs");
    assert_eq!(bridge, path.to_str().unwrap());
    assert!(path.is_file());
    let updated = sample(
        "setConfig",
        json!({
            "autoStart":false,"independentService":false,"host":"127.0.0.1","port":addr.port(),
            "regenerate":true,"approval":{"name":"start_service","policy":"confirm"},
            "allowRemote":false,"allowedOrigins":["http://localhost:80/"]
        }),
    );
    assert_eq!(updated["allowedOrigins"], json!(["http://localhost"]));
    let token = updated["token"].as_str().unwrap();
    assert!(!token.is_empty() && initial["token"] != token);
    assert_eq!(sample("oneClick", json!({"client":"claudeCode"})), true);
    let profile: Value =
        serde_json::from_slice(&fs::read(home.join(".claude.json")).unwrap()).unwrap();
    let entry = &profile["mcpServers"]["flyenv"];
    assert_eq!(entry["type"], "http");
    assert_eq!(entry["url"], format!("http://{addr}"));
    assert!(entry["headers"]["Authorization"] == format!("Bearer {token}"));

    drop(socket);
    assert_eq!(sample("start", json!({}))["running"], true);
    let initialized = event(send(
        addr,
        token,
        "initialize",
        json!({"protocolVersion":"2025-06-18"}),
    ));
    assert_eq!(initialized["serverInfo"]["name"], "flyenv");
    assert_eq!(initialized["protocolVersion"], "2025-06-18");
    let disabled = sample(
        "setToolsEnabled",
        json!({"names":["list_sites"],"enabled":false}),
    );
    assert!(
        !disabled["enabledTools"]
            .as_array()
            .unwrap()
            .contains(&json!("list_sites"))
    );
    let listed = event(send(addr, token, "tools/list", json!({})));
    assert!(
        !listed["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["name"] == "list_sites")
    );

    let unknown = event(send(
        addr,
        token,
        "tools/call",
        json!({"name":"removed_plugin","arguments":{"content":"private fixture"}}),
    ));
    assert_eq!(unknown["isError"], true);
    assert!(
        !fs::read_to_string(root.join("mcp/audit.log"))
            .unwrap_or_default()
            .contains("private fixture")
    );
    for answer in ["cancel", "once", "disable", "always"] {
        let stream = send(
            addr,
            token,
            "tools/call",
            json!({"name":"start_service","arguments":{"flag":"wire-unknown-module"}}),
        );
        let deadline = Instant::now() + Duration::from_secs(5);
        let prompts = loop {
            let prompts = sample("pendingApproval", json!({}));
            if !prompts.as_array().unwrap().is_empty() {
                break prompts;
            }
            assert!(Instant::now() < deadline, "No MCP approval prompt");
            std::thread::sleep(Duration::from_millis(15));
        };
        assert_eq!(prompts[0]["name"], "start_service");
        assert_eq!(prompts[0]["detail"], "flag: wire-unknown-module");
        assert_eq!(
            request("answerApproval", &json!({"id":"stale","answer":"once"})),
            false
        );
        if answer == "disable" {
            for enabled in [false, true] {
                request(
                    "setToolsEnabled",
                    &json!({"names":["start_service"],"enabled":enabled}),
                );
            }
            assert_eq!(
                request(
                    "answerApproval",
                    &json!({"id":prompts[0]["id"],"answer":"always"})
                ),
                false
            );
            assert_eq!(event(stream)["isError"], true);
            continue;
        }
        let reply = json!({"id":prompts[0]["id"],"answer":answer});
        assert_eq!(sample("answerApproval", reply.clone()), true);
        let settings = request("getConfig", &json!({}));
        assert_eq!(request("answerApproval", &reply), false);
        let result = event(stream);
        assert_eq!(result["isError"], true);
        let text = result["content"][0]["text"].as_str().unwrap();
        assert!(text.contains(if answer == "cancel" {
            "cancelled"
        } else {
            "wire-unknown-module"
        }));
        let policy = settings["approval"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["name"] == "start_service")
            .unwrap();
        assert_eq!(
            policy["policy"],
            if answer == "always" {
                "auto"
            } else {
                "confirm"
            }
        );
    }
    assert_eq!(request("pendingApproval", &json!({})), json!([]));
    assert_eq!(sample("stop", json!({}))["running"], false);
    app.shutdown().unwrap();
    // Keep the live token out of exported wire data.
    for name in ["getConfig", "setConfig", "setToolsEnabled"] {
        assert!(data[name]["result"]["token"].is_string());
        data[name]["result"]["token"] = json!("fixture");
    }
    fs::write(root.join("wire.json"), serde_json::to_vec(&data).unwrap()).unwrap();
}

#[path = "../sql_server/management.rs"]
mod management;
#[path = "../sql_server/mod.rs"]
mod sql_server;

#[test]
#[ignore = "Requires FLYENV_TEST_MYSQL_BIN pointing to mariadbd"]
fn mariadb_context_and_approved_stop() {
    use sql_server::api;
    let bin = PathBuf::from(std::env::var_os("FLYENV_TEST_MYSQL_BIN").unwrap())
        .canonicalize()
        .unwrap();
    assert_eq!(management::family_of(&bin), "mariadb");
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = listener.local_addr().unwrap();
    fs::write(
        root.join("mcp.json"),
        json!({"port":addr.port(),"maskSecrets":true}).to_string(),
    )
    .unwrap();
    let app = AppContext::open(root).unwrap();
    let (port, _) = management::start(&app, &bin);
    let config = api(&app, "mcp.ext.getConfig", json!({}));
    let token = config["token"].as_str().unwrap();
    drop(listener);
    assert_eq!(api(&app, "mcp.ext.start", json!({}))["running"], true);
    let release = sql_server::success(&bin, "mariadb", port, "SELECT VERSION()", "root");
    let version = release.split('-').next().unwrap();
    let tool = |name: &str| {
        send(
            addr,
            token,
            "tools/call",
            json!({"name":name,"arguments":{"flag":"mariadb","version":version}}),
        )
    };
    let reply = event(tool("get_database_connection_info"));
    assert_eq!(reply["isError"], false);
    let info: Value = serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(info["flag"], "mariadb");
    assert_eq!(info["bin"], json!(bin));
    assert_eq!(info["running"], true);
    assert_eq!(info["port"], port);
    assert_eq!(info["socket"], format!("/tmp/flyenv test-{port}.sock"));
    assert!(info["password"] == "******");
    for (command, state) in [("stop_service", "stopped"), ("start_service", "running")] {
        let stream = tool(command);
        stream
            .set_read_timeout(Some(Duration::from_secs(40)))
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let pending = api(&app, "mcp.ext.pendingApproval", json!({}));
            if let Some(prompt) = pending.as_array().unwrap().first() {
                assert_eq!(prompt["name"], command);
                assert_eq!(
                    prompt["detail"],
                    format!("flag: mariadb\nversion: {version}")
                );
                assert_eq!(
                    api(
                        &app,
                        "mcp.ext.answerApproval",
                        json!({"id":prompt["id"],"answer":"once"})
                    ),
                    true
                );
                break;
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(15));
        }
        assert_eq!(event(stream)["isError"], false);
        assert_eq!(api(&app, "mariadb.status", json!({}))["state"], state);
    }
    assert_eq!(
        sql_server::success(&bin, "mariadb", port, "SELECT 42", "root"),
        "42"
    );
    app.shutdown().unwrap();
}
