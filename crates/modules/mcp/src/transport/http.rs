use super::{Config, Host};
use flyenv_platform::command::{Cancellation, check_active};
use http_body_util::{BodyExt, Full, Limited, combinators::UnsyncBoxBody};
use hyper::{
    Method, Request, Response, StatusCode,
    body::{Body, Bytes, Frame, Incoming},
    header::{self as h, HeaderMap, HeaderValue},
};
use serde_json::{Value, json};
use std::{
    convert::Infallible,
    net::{IpAddr, Ipv4Addr},
    pin::Pin,
    sync::{Arc, Weak},
    task::{Context, Poll},
    time::Duration,
};
use tokio::{
    sync::{Semaphore, mpsc},
    time::{Instant, Interval},
};

// c39c72d MCPServer.checkAuth, plus the stateless streamable HTTP SDK defaults.
const METHODS: &str = "GET, POST, DELETE";
const HEADERS: &str =
    "accept, authorization, content-type, mcp-protocol-version, mcp-session-id, last-event-id";
use super::SUPPORTED;
const MAX_BODY: usize = 4 * 1024 * 1024;
const MAX_BATCH: usize = 100;
const KEEP_ALIVE: Duration = Duration::from_secs(15);

type Reply = Response<UnsyncBoxBody<Bytes, Infallible>>;

fn reply(status: StatusCode, data: impl Into<Bytes>) -> Reply {
    let mut response = Response::new(Full::new(data.into()).boxed_unsync());
    *response.status_mut() = status;
    response
}
fn error(status: StatusCode, body: Value) -> Reply {
    let mut response = reply(status, body.to_string());
    response.headers_mut().insert(
        h::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    response
}
fn rpc_error(status: StatusCode, code: i32, message: &str) -> Reply {
    error(
        status,
        json!({"jsonrpc":"2.0","id":null,"error":{"code":code,"message":message}}),
    )
}
fn denied(status: StatusCode, reason: &str) -> Reply {
    let mut response = error(status, json!({"error":reason}));
    if status == StatusCode::UNAUTHORIZED {
        response
            .headers_mut()
            .insert(h::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
    }
    response
}
fn listed(list: &str, item: &str) -> bool {
    list.split(", ").any(|v| v == item)
}
fn single<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    let mut values = headers.get_all(name).iter();
    let first = values.next()?.to_str().ok()?;
    values.next().is_none().then_some(first)
}
fn trusted(origin: &str, cfg: &Config) -> bool {
    let Some((scheme, authority)) = origin.split_once("://") else {
        return false;
    };
    if !matches!(scheme, "http" | "https") {
        return false;
    }
    ["127.0.0.1", "localhost"]
        .iter()
        .any(|host| authority == format!("{host}:{}", cfg.port))
        || (cfg.allow_remote && authority == format!("{}:{}", cfg.host, cfg.port))
        || cfg.allowed_origins.iter().any(|item| item == origin)
}

// Response headers are applied even on 401, invalid preflight and SDK errors.
// A missing origin is valid for CLI clients but never bypasses authentication.
fn authorize(
    method: &Method,
    headers: &HeaderMap,
    ip: IpAddr,
    cfg: &Config,
    cors: &mut HeaderMap,
) -> Option<Reply> {
    cors.insert(
        h::VARY,
        HeaderValue::from_static(if method == Method::OPTIONS {
            "Origin, Access-Control-Request-Method, Access-Control-Request-Headers"
        } else {
            "Origin"
        }),
    );
    let peer = ip.to_canonical();
    if !cfg.allow_remote
        && peer != IpAddr::V4(Ipv4Addr::LOCALHOST)
        && peer != IpAddr::V6(std::net::Ipv6Addr::LOCALHOST)
    {
        return Some(denied(StatusCode::FORBIDDEN, "remote access disabled"));
    }
    if headers.contains_key(h::ORIGIN) {
        if !single(headers, "origin").is_some_and(|o| trusted(o, cfg)) {
            return Some(denied(StatusCode::FORBIDDEN, "invalid origin"));
        }
        cors.insert(h::ACCESS_CONTROL_ALLOW_ORIGIN, headers[h::ORIGIN].clone());
        cors.insert(
            h::ACCESS_CONTROL_EXPOSE_HEADERS,
            HeaderValue::from_static("Mcp-Session-Id, MCP-Protocol-Version, WWW-Authenticate"),
        );
        if method == Method::OPTIONS && headers.contains_key(h::ACCESS_CONTROL_REQUEST_METHOD) {
            let methods_ok = single(headers, "access-control-request-method")
                .is_some_and(|v| listed(METHODS, v));
            let headers_ok = headers
                .get_all(h::ACCESS_CONTROL_REQUEST_HEADERS)
                .iter()
                .all(|v| {
                    v.to_str().is_ok_and(|s| {
                        s.split(',')
                            .map(str::trim)
                            .filter(|n| !n.is_empty())
                            .all(|n| listed(HEADERS, &n.to_ascii_lowercase()))
                    })
                });
            if !methods_ok || !headers_ok {
                return Some(denied(StatusCode::FORBIDDEN, "invalid preflight"));
            }
            cors.insert(
                h::ACCESS_CONTROL_ALLOW_METHODS,
                HeaderValue::from_static(METHODS),
            );
            cors.insert(
                h::ACCESS_CONTROL_ALLOW_HEADERS,
                HeaderValue::from_static(HEADERS),
            );
            return Some(reply(StatusCode::NO_CONTENT, Bytes::new()));
        }
    }
    let bearer = single(headers, "authorization").and_then(|s| s.strip_prefix("Bearer "));
    if cfg.token.trim().is_empty() || bearer != Some(cfg.token.as_str()) {
        return Some(denied(StatusCode::UNAUTHORIZED, "invalid token"));
    }
    None
}

pub(super) async fn respond<H: Host>(
    request: Request<Incoming>,
    peer: IpAddr,
    host: Weak<H>,
    workers: Arc<Semaphore>,
) -> Reply {
    let Some(host) = host.upgrade() else {
        return denied(StatusCode::SERVICE_UNAVAILABLE, "server stopped");
    };
    let Ok(cfg) = host.config() else {
        return denied(StatusCode::INTERNAL_SERVER_ERROR, "settings unavailable");
    };
    let mut cors = HeaderMap::new();
    let mut response = if let Some(result) =
        authorize(request.method(), request.headers(), peer, &cfg, &mut cors)
    {
        result
    } else {
        transport(request, peer, host, workers, &mut cors).await
    };
    response.headers_mut().extend(cors);
    response
}

fn version_error(headers: &HeaderMap) -> Option<Reply> {
    if !headers.contains_key("mcp-protocol-version") {
        return None;
    }
    let version = single(headers, "mcp-protocol-version").unwrap_or("");
    (!listed(SUPPORTED,version)).then(||rpc_error(StatusCode::BAD_REQUEST,-32000,&format!("Bad Request: Unsupported protocol version: {version} (supported versions: {SUPPORTED})")))
}
fn valid_message(message: &Value) -> bool {
    let Some(fields) = message.as_object() else {
        return false;
    };
    if message["jsonrpc"] != "2.0"
        || fields
            .get("id")
            .is_some_and(|id| !id.is_string() && !id.is_i64())
    {
        return false;
    }
    if message["method"].is_string() {
        return fields
            .keys()
            .all(|k| matches!(k.as_str(), "jsonrpc" | "id" | "method" | "params"))
            && fields.get("params").is_none_or(|params| {
                params.is_object() && params.get("_meta").is_none_or(Value::is_object)
            });
    }
    if message["result"].is_object() {
        return fields.len() == 3 && fields.contains_key("id");
    }
    fields
        .keys()
        .all(|k| matches!(k.as_str(), "jsonrpc" | "id" | "error"))
        && message["error"]["code"].is_i64()
        && message["error"]["message"].is_string()
}

async fn transport<H: Host>(
    request: Request<Incoming>,
    peer: IpAddr,
    host: Arc<H>,
    workers: Arc<Semaphore>,
    cors: &mut HeaderMap,
) -> Reply {
    let (parts, body) = request.into_parts();
    let headers = &parts.headers;
    let accepts = |mime: &str| {
        headers
            .get_all(h::ACCEPT)
            .iter()
            .any(|v| v.to_str().is_ok_and(|s| s.contains(mime)))
    };
    match parts.method {
        Method::GET => {
            if !accepts("text/event-stream") {
                return rpc_error(
                    StatusCode::NOT_ACCEPTABLE,
                    -32000,
                    "Not Acceptable: Client must accept text/event-stream",
                );
            }
            return version_error(headers).unwrap_or_else(|| sse(None, Cancellation::default()));
        }
        Method::DELETE => {
            return version_error(headers).unwrap_or_else(|| reply(StatusCode::OK, Bytes::new()));
        }
        Method::POST => {}
        _ => {
            let mut response = rpc_error(
                StatusCode::METHOD_NOT_ALLOWED,
                -32000,
                "Method not allowed.",
            );
            response
                .headers_mut()
                .insert(h::ALLOW, HeaderValue::from_static(METHODS));
            return response;
        }
    }
    if !accepts("text/event-stream") || !accepts("application/json") {
        return rpc_error(
            StatusCode::NOT_ACCEPTABLE,
            -32000,
            "Not Acceptable: Client must accept both application/json and text/event-stream",
        );
    }
    if !single(headers, "content-type").is_some_and(|ct| {
        !ct.contains(',')
            && ct
                .split(';')
                .next()
                .is_some_and(|s| s.trim().eq_ignore_ascii_case("application/json"))
    }) {
        return rpc_error(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            -32000,
            "Unsupported Media Type: Content-Type must be application/json",
        );
    }
    let too_large = || {
        rpc_error(
            StatusCode::PAYLOAD_TOO_LARGE,
            -32000,
            &format!("Payload Too Large: Request body must not exceed {MAX_BODY} bytes"),
        )
    };
    if body.size_hint().lower() > MAX_BODY as u64 {
        return too_large();
    }
    let bytes = match tokio::time::timeout(
        Duration::from_secs(30),
        Limited::new(body, MAX_BODY).collect(),
    )
    .await
    {
        Ok(Ok(data)) => data.to_bytes(),
        Ok(Err(e)) if e.is::<http_body_util::LengthLimitError>() => return too_large(),
        Ok(Err(_)) => {
            return rpc_error(StatusCode::BAD_REQUEST, -32700, "Parse error: Invalid JSON");
        }
        Err(_) => return rpc_error(StatusCode::REQUEST_TIMEOUT, -32000, "Request timeout"),
    };
    // Uploads can outlive an access-token rotation or an origin-list edit.
    // Recheck before a tool invocation and avoid reflecting a removed origin.
    let epoch = host.epoch();
    let Ok(current) = host.config() else {
        return denied(StatusCode::INTERNAL_SERVER_ERROR, "settings unavailable");
    };
    cors.clear();
    if let Some(response) = authorize(&Method::POST, headers, peer, &current, cors) {
        return response;
    }
    let mut messages = match serde_json::from_slice::<Value>(&bytes) {
        Ok(Value::Array(batch)) => batch,
        Ok(item) => vec![item],
        Err(_) => return rpc_error(StatusCode::BAD_REQUEST, -32700, "Parse error: Invalid JSON"),
    };
    if messages.len() > MAX_BATCH {
        return rpc_error(
            StatusCode::BAD_REQUEST,
            -32600,
            &format!("Invalid Request: Batch must not exceed {MAX_BATCH} messages"),
        );
    }
    if !messages.iter().all(valid_message) {
        return rpc_error(
            StatusCode::BAD_REQUEST,
            -32700,
            "Parse error: Invalid JSON-RPC message",
        );
    }
    if messages.iter().any(|m| m["method"] == "initialize") {
        if messages.len() != 1 {
            return rpc_error(
                StatusCode::BAD_REQUEST,
                -32600,
                "Invalid Request: Only one initialization request is allowed",
            );
        }
    } else if let Some(error) = version_error(headers) {
        return error;
    }
    // Stateless per-request SDK servers have no pending calls or subscriptions.
    messages.retain(|m| m.get("method").is_some() && m.get("id").is_some());
    if messages.is_empty() {
        return reply(StatusCode::ACCEPTED, Bytes::new());
    }
    let Ok(permit) = workers.try_acquire_owned() else {
        return denied(StatusCode::SERVICE_UNAVAILABLE, "server busy");
    };
    let (send, receive) = mpsc::channel(1);
    let cancel = Cancellation::default();
    let token = cancel.clone();
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        token.run(|| {
            for message in messages {
                if send.is_closed() || check_active().is_err() || host.epoch() != epoch {
                    break;
                }
                if let Some(response) = host.dispatch(message, epoch)
                    && send
                        .blocking_send(Bytes::from(format!("event: message\ndata: {response}\n\n")))
                        .is_err()
                {
                    break;
                }
            }
        })
    });
    sse(Some(receive), cancel)
}

fn sse(events: Option<mpsc::Receiver<Bytes>>, cancel: Cancellation) -> Reply {
    let timer = tokio::time::interval_at(Instant::now() + KEEP_ALIVE, KEEP_ALIVE);
    let mut response = Response::new(
        Events {
            events,
            cancel,
            timer,
        }
        .boxed_unsync(),
    );
    let headers = response.headers_mut();
    headers.insert(
        h::CONTENT_TYPE,
        HeaderValue::from_static("text/event-stream"),
    );
    headers.insert(
        h::CACHE_CONTROL,
        HeaderValue::from_static("no-cache, no-transform"),
    );
    headers.insert(h::CONNECTION, HeaderValue::from_static("keep-alive"));
    headers.insert("x-accel-buffering", HeaderValue::from_static("no"));
    response
}

struct Events {
    events: Option<mpsc::Receiver<Bytes>>,
    cancel: Cancellation,
    timer: Interval,
}
impl Drop for Events {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}
impl Body for Events {
    type Data = Bytes;
    type Error = Infallible;
    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<std::result::Result<Frame<Bytes>, Infallible>>> {
        if let Some(events) = &mut self.events
            && let Poll::Ready(item) = events.poll_recv(cx)
        {
            return Poll::Ready(item.map(|data| Ok(Frame::data(data))));
        }
        self.timer
            .poll_tick(cx)
            .map(|_| Some(Ok(Frame::data(Bytes::from_static(b": keepalive\n\n")))))
    }
}
