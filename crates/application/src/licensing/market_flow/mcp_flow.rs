//! MCP tools over the real loopback listener in the isolated marketplace child.
use super::*;
use std::net::TcpStream;
#[cfg(test)]
fn send(addr: SocketAddr, token: &str, method: &str, params: Value) -> TcpStream {
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(3)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let body = json!({"jsonrpc":"2.0","id":1,"method":method,"params":params}).to_string();
    write!(stream,"POST /mcp HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nAccept: application/json, text/event-stream\r\nContent-Length: {}\r\n\r\n{body}",body.len()).unwrap();
    stream
}

#[cfg(test)]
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

#[cfg(test)]
fn result(response: Value, failed: bool) -> Value {
    assert_eq!(response["isError"], failed, "{response}");
    serde_json::from_str(response["content"][0]["text"].as_str().unwrap()).unwrap()
}
#[cfg(test)]
pub(super) fn verify(app: &AppContext, root: &Path, sample: &Value) -> Result<()> {
    let request = |name: &str, body: Value| call(app, &format!("mcp.ext.{name}"), body);
    let local = || {
        request("listTools", json!({})).map(|list| {
            list.as_array()
                .unwrap()
                .iter()
                .filter(|v| v["pluginId"] == "ai-memory")
                .cloned()
                .collect::<Vec<_>>()
        })
    };
    let definitions = local()?;
    assert_eq!(definitions.len(), 5);
    assert!(
        definitions
            .iter()
            .all(|v| v["descriptionZh"].as_str().is_some_and(|v| !v.is_empty()))
    );
    assert_eq!(request("status", json!({}))?["running"], false);
    let addr = TcpListener::bind(("127.0.0.1", 0))?.local_addr()?;
    let cfg = request(
        "setConfig",
        json!({"host":"127.0.0.1","port":addr.port(),"allowRemote":false}),
    )?;
    let token = cfg["token"].as_str().unwrap();
    assert!(
        request(
            "oneClick",
            json!({"client":"codex","expectedUrl":"http://127.0.0.1:1","expectedToken":"stale"})
        )
        .is_err()
    );
    let state = root.join("plugins.json");
    let original = fs::read(&state)?;
    fs::write(&state, "{")?;
    let invalid = local();
    fs::write(&state, original)?;
    assert!(invalid.is_err());
    assert_eq!(local()?.len(), 5);
    assert_eq!(request("start", json!({}))?["running"], true);
    let list = || {
        event(send(addr, token, "tools/list", json!({})))["tools"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|v| v["name"].as_str().unwrap().starts_with("flyenv_memory_"))
            .cloned()
            .collect::<Vec<_>>()
    };
    assert!(list().is_empty());
    let issue = |name: &str, input: &Value| {
        send(
            addr,
            token,
            "tools/call",
            json!({"name":format!("flyenv_memory_{name}"),"arguments":input}),
        )
    };
    let search = json!({"scope":"global"});
    assert_eq!(
        result(event(issue("search", &search)), true)["error_code"],
        "tool_disabled"
    );
    let names = definitions.iter().map(|v| &v["name"]).collect::<Vec<_>>();
    request("setToolsEnabled", json!({"names":names,"enabled":true}))?;
    let tools = list();
    assert_eq!(tools.len(), 5);
    assert!(
        tools
            .iter()
            .all(|t| t["annotations"]["openWorldHint"] == false
                && t.get("method").is_none()
                && t["inputSchema"]["type"] == "object")
    );
    assert_eq!(
        result(
            event(issue(
                "store",
                &json!({"content":"invalid private fixture"})
            )),
            true
        )["error_code"],
        "invalid_input"
    );
    assert_eq!(request("pendingApproval", json!({}))?, json!([]));
    let pending = || {
        for _ in 0..250 {
            let rows = request("pendingApproval", json!({})).unwrap();
            if let Some(id) = rows[0]["id"].as_str() {
                return id.to_owned();
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("approval did not arrive")
    };
    let mut draft = sample["draft"].clone();
    draft["request_id"] = json!(uuid::Uuid::new_v4().to_string());
    draft["content"] = json!("private fixture body");
    for answer in ["cancel", "replace", "once"] {
        let response = issue("store", &draft);
        let id = pending();
        if answer == "replace" {
            call(
                app,
                "plugins.toggle",
                json!({"id":"ai-memory","enabled":false}),
            )?;
            assert!(list().is_empty() && local()?.is_empty());
            call(
                app,
                "plugins.toggle",
                json!({"id":"ai-memory","enabled":true}),
            )?;
        }
        let choice = if answer == "replace" {
            "always"
        } else {
            answer
        };
        assert_eq!(
            request("answerApproval", json!({"id":id,"answer":choice}))?,
            true
        );
        let value = result(event(response), answer != "once");
        match answer {
            "cancel" => assert_eq!(value["outcome"], "cancelled"),
            "replace" => assert_eq!(value["error_code"], "plugin_stale_generation"),
            _ => assert_eq!(value["outcome"], "success"),
        }
        let rows = result(event(issue("search", &search)), false);
        assert_eq!(
            rows["data"]["results"].as_array().unwrap().len(),
            if answer == "once" { 2 } else { 1 }
        );
    }
    let calls = call(
        app,
        "plugins.memory",
        json!({"method":"diagnostics","args":[]}),
    )?;
    assert_eq!(calls.as_array().unwrap().len(), 8);
    assert!(
        calls
            .as_array()
            .unwrap()
            .iter()
            .all(|v| v["pluginId"] == "ai-memory")
    );
    assert!(!calls.to_string().contains("private fixture"));
    let audit = fs::read_to_string(root.join("mcp/audit.log"))?;
    assert!(!audit.contains("private fixture") && !audit.contains("Central storage"));
    assert!(audit.contains("flyenv_memory_store"));
    request("stop", json!({}))?;
    Ok(())
}
