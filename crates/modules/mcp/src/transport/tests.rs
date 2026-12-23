use super::*;
use flyenv_platform::command::check_active;
use serde_json::json;
use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpStream},
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Instant,
};

struct Stub {
    config: Mutex<Config>,
    calls: AtomicUsize,
    cancelled: AtomicUsize,
}
#[cfg(test)]
impl Host for Stub {
    fn config(&self) -> Result<Config> {
        Ok(self.config.lock().unwrap().clone())
    }
    fn epoch(&self) -> u64 {
        u64::from(self.config.lock().unwrap().token.is_empty())
    }
    fn dispatch(&self, request: Value, _: u64) -> Option<Value> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if request["method"] == "revoke" {
            self.config.lock().unwrap().token.clear();
        }
        if request["method"] == "wait" {
            let until = Instant::now() + Duration::from_secs(3);
            while Instant::now() < until {
                if check_active().is_err() {
                    self.cancelled.fetch_add(1, Ordering::SeqCst);
                    return None;
                }
                thread::sleep(Duration::from_millis(5));
            }
        }
        Some(json!({"jsonrpc":"2.0","id":request["id"],"result":{"ok":true}}))
    }
}
fn configure(cfg: &mut Config) {
    cfg.allow_remote = false;
    cfg.host = "203.0.113.10".into();
    cfg.port = 0;
    cfg.token = "fixture".into();
    cfg.allowed_origins = vec!["https://preview.test".into()];
}
#[cfg(test)]
fn serve_fixture() -> (Arc<Stub>, Listener) {
    let mut cfg = Config::default();
    configure(&mut cfg);
    let host = Arc::new(Stub {
        config: Mutex::new(cfg),
        calls: AtomicUsize::new(0),
        cancelled: AtomicUsize::new(0),
    });
    let server = Listener::bind(&host, &host.config().unwrap()).unwrap();
    let mut cfg = host.config.lock().unwrap();
    cfg.port = server.address.port();
    drop(cfg);
    assert!(server.running());
    assert_eq!(
        server.address.ip(),
        "127.0.0.1".parse::<std::net::IpAddr>().unwrap()
    );
    (host, server)
}

const AUTH: &str = "Authorization: Bearer fixture\r\n";
const MIME: &str = "Content-Type: Application/JSON; charset=utf-8\r\nAccept: application/json, text/event-stream\r\n";
const PING: &str = r#"{"jsonrpc":"2.0","method":"ping","id":1}"#;

#[cfg(test)]
fn send(address: SocketAddr, method: &str, path: &str, headers: &str, body: &str) -> TcpStream {
    let mut client = TcpStream::connect(address).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    // Send the small fixture in one buffer. A server may reject headers
    // before a subsequent write of the body reaches the socket.
    let request = format!(
        "{method} {path} HTTP/1.1\r\nHost: {address}\r\n{headers}Content-Length: {}\r\n\r\n{body}",
        body.len()
    );
    client.write_all(request.as_bytes()).unwrap();
    client
}
#[cfg(test)]
fn request(address: SocketAddr, method: &str, headers: &str, body: &str) -> String {
    let mut client = send(
        address,
        method,
        "/mcp",
        &format!("Connection: close\r\n{headers}"),
        body,
    );
    let mut wire = String::new();
    client.read_to_string(&mut wire).unwrap();
    wire
}
fn status(wire: &str, expected: u16) {
    assert!(wire.starts_with(&format!("HTTP/1.1 {expected} ")), "{wire}");
}
#[cfg(test)]
fn headers(stream: &mut TcpStream) -> String {
    let mut line = Vec::new();
    while !line.ends_with(b"\r\n\r\n") {
        let mut byte = [0];
        stream.read_exact(&mut byte).unwrap();
        line.push(byte[0]);
    }
    String::from_utf8(line).unwrap()
}

#[test]
fn cors_preflight_is_scoped_and_token_rotation_is_immediate() {
    let (host, server) = serve_fixture();
    let addr = server.address;
    let origin = "Origin: https://preview.test\r\n";
    let preflight = format!(
        "{origin}Access-Control-Request-Method: POST\r\nAccess-Control-Request-Headers: AUTHORIZATION, content-type, MCP-Protocol-Version\r\n"
    );
    let wire = request(addr, "OPTIONS", &preflight, "");
    status(&wire, 204);
    assert!(wire.contains("access-control-allow-origin: https://preview.test\r\n"));
    assert!(
        wire.contains(
            "vary: Origin, Access-Control-Request-Method, Access-Control-Request-Headers"
        )
    );
    assert!(wire.contains("access-control-allow-methods: GET, POST, DELETE"));
    assert!(wire.contains("access-control-allow-headers: accept, authorization, content-type, mcp-protocol-version, mcp-session-id, last-event-id"));
    status(
        &request(addr, "OPTIONS", &preflight.replace("POST", "PUT"), ""),
        403,
    );
    status(
        &request(
            addr,
            "OPTIONS",
            &preflight.replace("content-type", "bad-header"),
            "",
        ),
        403,
    );
    let unauthorized = request(addr, "POST", origin, "");
    status(&unauthorized, 401);
    assert!(unauthorized.contains("www-authenticate: Bearer"));
    assert!(unauthorized.contains(
        "access-control-expose-headers: Mcp-Session-Id, MCP-Protocol-Version, WWW-Authenticate"
    ));
    for denied in [
        "null",
        "https://preview.test/",
        "http://preview.test",
        "https://preview.test.example",
        "file://localhost",
    ] {
        let response = request(addr, "POST", &format!("Origin: {denied}\r\n{AUTH}"), "");
        status(&response, 403);
        assert!(!response.contains("access-control-allow-origin:"));
    }
    for allowed in ["http://localhost", "https://127.0.0.1"] {
        status(
            &request(
                addr,
                "DELETE",
                &format!("Origin: {allowed}:{}\r\n{AUTH}", addr.port()),
                "",
            ),
            200,
        );
    }
    status(&request(addr, "DELETE", &format!("{AUTH}{AUTH}"), ""), 401);
    host.config.lock().unwrap().token = "second".into();
    status(&request(addr, "DELETE", AUTH, ""), 401);
    status(
        &request(addr, "DELETE", "Authorization: Bearer second\r\n", ""),
        200,
    );
    assert_eq!(host.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn envelopes_notifications_and_batches_are_checked_before_dispatch() {
    let (host, server) = serve_fixture();
    let addr = server.address;
    let valid = format!("{AUTH}{MIME}");
    let post = |body: &str| request(addr, "POST", &valid, body);
    status(&request(addr, "GET", AUTH, ""), 406);
    status(&request(addr, "POST", AUTH, PING), 406);
    status(
        &request(
            addr,
            "POST",
            &valid.replace("Application/JSON", "text/plain"),
            PING,
        ),
        415,
    );
    status(
        &request(
            addr,
            "POST",
            &format!("{valid}mcp-protocol-version: unknown\r\n"),
            PING,
        ),
        400,
    );
    status(&request(addr, "PUT", AUTH, ""), 405);
    status(&post("{"), 400);
    status(&post(&format!("[{PING},{{}}]")), 400);
    status(&post(&format!("[{}]", [PING; 101].join(","))), 400);
    status(
        &post(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#),
        202,
    );
    assert_eq!(host.calls.load(Ordering::SeqCst), 0);
    let wire = post(&format!("[{PING},{}]", PING.replace(":1", ":2")));
    status(&wire, 200);
    assert!(wire.contains("content-type: text/event-stream"));
    assert!(!wire.contains("mcp-session-id:"));
    assert_eq!(wire.matches("event: message\ndata: ").count(), 2);
    assert!(wire.contains("\"id\":1") && wire.contains("\"id\":2"));
    assert_eq!(host.calls.load(Ordering::SeqCst), 2);
}

fn wait_for(counter: &AtomicUsize, value: usize) {
    let until = Instant::now() + Duration::from_secs(1);
    while counter.load(Ordering::SeqCst) < value {
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn client_disconnect_and_stop_cancel_waits_close_sse_and_release_port() {
    let (host, mut listener) = serve_fixture();
    let addr = listener.address;
    let cfg = host.config().unwrap();
    assert!(matches!(Listener::bind(&host,&cfg),Err(e) if e.code=="portInUse"));
    let mut sse = send(
        addr,
        "GET",
        "/",
        &format!("{AUTH}Accept: text/event-stream\r\n"),
        "",
    );
    status(&headers(&mut sse), 200);
    let pending = || {
        let mut stream = send(
            addr,
            "POST",
            "/",
            &format!("{AUTH}{MIME}"),
            &PING.replace("ping", "wait"),
        );
        status(&headers(&mut stream), 200);
        stream
    };
    let first = pending();
    wait_for(&host.calls, 1);
    drop(first);
    wait_for(&host.cancelled, 1);
    let _second = pending();
    wait_for(&host.calls, 2);
    let start = Instant::now();
    listener.stop();
    assert!(start.elapsed() < Duration::from_millis(300));
    wait_for(&host.cancelled, 2);
    assert!(!listener.running());
    listener.stop();
    let mut byte = [0];
    match sse.read(&mut byte) {
        Ok(count) => assert_eq!(count, 0),
        Err(e) => assert_eq!(e.kind(), io::ErrorKind::ConnectionReset),
    }
    let restarted = Listener::bind(&host, &cfg).unwrap();
    status(&request(restarted.address, "DELETE", AUTH, ""), 200);
}

#[test]
fn pending_upload_cannot_use_a_revoked_token() {
    let (host, server) = serve_fixture();
    let mut stream = TcpStream::connect(server.address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    write!(stream,"POST / HTTP/1.1\r\nHost: {}\r\n{AUTH}{MIME}Expect: 100-continue\r\nContent-Length: {}\r\n\r\n",server.address,PING.len()).unwrap();
    status(&headers(&mut stream), 100);
    host.config.lock().unwrap().token.clear();
    stream.write_all(PING.as_bytes()).unwrap();
    status(&headers(&mut stream), 401);
    assert_eq!(host.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn a_batch_cannot_continue_after_its_authorization_was_revoked() {
    let (host, server) = serve_fixture();
    let batch = format!(
        "[{},{}]",
        PING.replace("ping", "revoke"),
        PING.replace(":1", ":2")
    );
    let wire = request(server.address, "POST", &format!("{AUTH}{MIME}"), &batch);
    status(&wire, 200);
    assert_eq!(host.calls.load(Ordering::SeqCst), 1);
}
