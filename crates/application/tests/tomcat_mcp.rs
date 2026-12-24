//! Read-only client through the same local MCP HTTP endpoint used by desktop clients.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    time::Duration,
};

#[test]
#[ignore = "requires FLYENV_TEST_TOMCAT, JAVA_HOME, and an isolated HOME"]
fn tomcat_file_targets() {
    let install = PathBuf::from(env::var_os("FLYENV_TEST_TOMCAT").unwrap())
        .canonicalize()
        .unwrap();
    let version = install
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .strip_prefix("apache-tomcat-")
        .unwrap();
    let bin = install.join("bin/catalina.sh");
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let socket = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = socket.local_addr().unwrap();
    fs::write(
        root.join("mcp.json"),
        json!({"port":addr.port()}).to_string(),
    )
    .unwrap();
    let app = AppContext::open(root.clone()).unwrap();
    let api = |name: &str, args: Value| {
        serde_json::from_str::<Value>(&app.request(name, &args.to_string()).unwrap()).unwrap()
    };
    let other = env::var_os("FLYENV_TEST_TOMCAT_SECOND")
        .map(|path| PathBuf::from(path).canonicalize().unwrap());
    let dirs: Vec<_> = std::iter::once(&install).chain(other.as_ref()).collect();
    api("tomcat.scan", json!({"dirs":dirs}));
    api(
        "tomcatPreferences.save",
        json!({"selected":bin,"dirs":dirs,"notes":{}}),
    );
    let cfg = api("mcp.ext.getConfig", json!({}));
    let token = cfg["token"].as_str().unwrap();
    drop(socket);
    assert_eq!(api("mcp.ext.start", json!({}))["running"], true);
    let request = |name: &str, version: &str| {
        let body=json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":name,"arguments":{"flag":"tomcat","version":version}}}).to_string();
        let mut socket = TcpStream::connect(addr).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(90)))
            .unwrap();
        write!(socket,"POST /mcp HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nAccept: application/json, text/event-stream\r\nContent-Length: {}\r\n\r\n{body}",body.len()).unwrap();
        for line in BufReader::new(socket).lines() {
            if let Some(data) = line.unwrap().strip_prefix("data: ") {
                let response: Value = serde_json::from_str(data).unwrap();
                let result = &response["result"];
                assert_eq!(result["isError"], false, "{name} {result}");
                return serde_json::from_str::<Value>(
                    result["content"][0]["text"].as_str().unwrap(),
                )
                .unwrap();
            }
        }
        panic!("Missing Tomcat MCP response");
    };
    let call = |name: &str| request(name, version);
    let info = call("get_service_exec_info");
    assert_eq!(info["bin"], json!(bin));
    let base = root
        .join("tomcat/profiles")
        .join(format!("tomcat{}", version.split('.').next().unwrap()));
    let paths = call("list_config_files");
    assert_eq!(paths, info["configFiles"]);
    assert_eq!(paths.as_array().unwrap().len(), 7);
    assert_eq!(paths[0]["path"], json!(base.join("conf/server.xml")));
    assert_eq!(
        call("list_log_files"),
        json!([{"name":"catalina.out","path":base.join("logs/catalina.out"),"exists":false}])
    );
    assert!(!base.exists());
    api("tomcat.configRead", json!({}));
    let paths = call("list_config_files");
    assert!(
        paths
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["exists"] == true)
    );
    if let Some(other) = other {
        let second = other
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .strip_prefix("apache-tomcat-")
            .unwrap();
        let second_base = root
            .join("tomcat/profiles")
            .join(format!("tomcat{}", second.split('.').next().unwrap()));
        assert_ne!(base, second_base);
        let info = request("get_service_exec_info", second);
        assert_eq!(info["bin"], json!(other.join("bin/catalina.sh")));
        let files = request("list_config_files", second);
        assert_eq!(files, info["configFiles"]);
        assert_eq!(files.as_array().unwrap().len(), 7);
        assert_eq!(files[0]["path"], json!(second_base.join("conf/server.xml")));
        assert_eq!(
            request("list_log_files", second),
            json!([{"name":"catalina.out","path":second_base.join("logs/catalina.out"),"exists":false}])
        );
        assert!(!second_base.exists());
        assert_eq!(call("list_config_files"), paths);
        assert_eq!(call("get_service_exec_info")["bin"], json!(bin));
        println!("MCP versions {version} -> {second} -> {version} isolated; second profile absent");
    }
    app.shutdown().unwrap();
    assert!(TcpListener::bind(addr).is_ok());
}
