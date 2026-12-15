//! Static HTTP behavior exposed by the original HttpServer's default serve-handler options.

use super::{
    index,
    root::{Entry, Root},
};
use futures_util::TryStreamExt;
use http_body_util::{BodyExt, Full, StreamBody, combinators::UnsyncBoxBody};
use hyper::{
    Method, Request, Response, StatusCode,
    body::{Bytes, Frame, Incoming},
    header::{self, HeaderMap, HeaderValue},
    server::conn::http1,
    service::service_fn,
};
use hyper_util::rt::{TokioIo, TokioTimer};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use std::{
    convert::Infallible,
    fs::{File, Metadata},
    io::{self, Seek, SeekFrom},
    path::Path,
    sync::Arc,
    time::Duration,
};
use tokio::{io::AsyncReadExt, net::TcpStream};
use tokio_util::io::ReaderStream;

const JSON: &str = "application/json; charset=utf-8";
const HTML: &str = "text/html; charset=utf-8";
const URI_COMPONENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

type Body = UnsyncBoxBody<Bytes, io::Error>;

pub async fn connection(stream: TcpStream, root: Arc<Root>) {
    let service = service_fn(move |request| {
        let root = Arc::clone(&root);
        async move { Ok::<_, Infallible>(respond(request, root).await) }
    });
    let _ = http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(Duration::from_secs(60))
        .serve_connection(TokioIo::new(stream), service)
        .await;
}

async fn respond(request: Request<Incoming>, root: Arc<Root>) -> Response<Body> {
    let (request, _) = request.into_parts();
    let head = request.method == Method::HEAD;
    let wants_json = request
        .headers
        .get(header::ACCEPT)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.contains("application/json"));
    let output = tokio::task::spawn_blocking(move || prepare(&root, &request, wants_json))
        .await
        .unwrap_or_else(|_| failure(None, StatusCode::INTERNAL_SERVER_ERROR, wants_json));
    output.into_response(head)
}

struct Output {
    status: StatusCode,
    headers: HeaderMap,
    content: Content,
}

enum Content {
    Bytes(Bytes),
    File(File, u64),
}

impl Output {
    fn bytes(status: StatusCode, mime: Option<&'static str>, content: impl Into<Bytes>) -> Self {
        let content = content.into();
        let mut headers = HeaderMap::new();
        set(
            &mut headers,
            header::CONTENT_LENGTH,
            content.len().to_string(),
        );
        if let Some(mime) = mime {
            headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(mime));
        }
        Self {
            status,
            headers,
            content: Content::Bytes(content),
        }
    }

    fn into_response(mut self, head: bool) -> Response<Body> {
        for header in [
            header::ACCESS_CONTROL_ALLOW_ORIGIN,
            header::ACCESS_CONTROL_ALLOW_HEADERS,
            header::ACCESS_CONTROL_ALLOW_METHODS,
        ] {
            self.headers.insert(header, HeaderValue::from_static("*"));
        }
        let full = |content| {
            Full::new(content)
                .map_err(|never| match never {})
                .boxed_unsync()
        };
        let body = if head {
            full(Bytes::new())
        } else {
            match self.content {
                Content::Bytes(content) => full(content),
                Content::File(file, len) => {
                    let stream = ReaderStream::with_capacity(
                        tokio::fs::File::from_std(file).take(len),
                        64 * 1024,
                    );
                    StreamBody::new(stream.map_ok(Frame::data)).boxed_unsync()
                }
            }
        };
        let mut response = Response::new(body);
        *response.status_mut() = self.status;
        *response.headers_mut() = self.headers;
        response
    }
}

fn prepare(root: &Root, request: &hyper::http::request::Parts, wants_json: bool) -> Output {
    let path = request.uri.path();
    let Some(decoded) = decode(path) else {
        return failure(Some(root), StatusCode::BAD_REQUEST, wants_json);
    };
    let parts: Vec<_> = decoded.split('/').filter(|part| !part.is_empty()).collect();
    if parts.iter().any(|part| matches!(*part, "." | "..")) {
        return failure(Some(root), StatusCode::BAD_REQUEST, wants_json);
    }
    if !decoded.ends_with('/')
        && let Some(last) = parts.last()
    {
        // The original removes one suffix per redirect, including /index.
        let redirected = if *last == "index" {
            Some(uri_path(&parts[..parts.len() - 1]))
        } else {
            last.strip_suffix(".html").map(|clean| {
                let mut target = parts[..parts.len() - 1].to_vec();
                target.push(clean);
                uri_path(&target)
            })
        };
        if let Some(target) = redirected {
            let mut result = Output::bytes(StatusCode::MOVED_PERMANENTLY, None, Bytes::new());
            set(&mut result.headers, header::LOCATION, target);
            return result;
        }
    }
    match resolve(root, &parts, decoded.ends_with('/')) {
        Ok(Some(Resolved::File(file, metadata, name))) => {
            file_output(file, &metadata, &name, &request.headers, StatusCode::OK).unwrap_or_else(
                |_| failure(Some(root), StatusCode::INTERNAL_SERVER_ERROR, wants_json),
            )
        }
        Ok(Some(Resolved::Directory(dir))) => {
            match index::listing(root.name(), &dir, &parts, wants_json) {
                Ok(page) => Output::bytes(
                    StatusCode::OK,
                    Some(if wants_json { JSON } else { HTML }),
                    page,
                ),
                Err(_) => failure(Some(root), StatusCode::INTERNAL_SERVER_ERROR, wants_json),
            }
        }
        Ok(None) => failure(Some(root), StatusCode::NOT_FOUND, wants_json),
        Err(_) => failure(Some(root), StatusCode::INTERNAL_SERVER_ERROR, wants_json),
    }
}

enum Resolved {
    File(File, Metadata, String),
    Directory(cap_std::fs::Dir),
}

fn resolve(root: &Root, parts: &[&str], trailing_slash: bool) -> io::Result<Option<Resolved>> {
    let basename = parts.last().copied().unwrap_or_default();
    let direct_first = Path::new(basename).extension().is_some();
    if direct_first && let Some(entry) = lookup_direct(root, parts, trailing_slash)? {
        return Ok(Some(entry));
    }
    let mut index = parts.to_vec();
    index.push("index.html");
    if let Some(entry) = lookup(root, &index)? {
        return Ok(Some(entry));
    }
    if !basename.is_empty() && basename != ".html" {
        let html = format!("{basename}.html");
        let mut related = parts[..parts.len() - 1].to_vec();
        related.push(&html);
        if let Some(entry) = lookup(root, &related)? {
            return Ok(Some(entry));
        }
    }
    if direct_first {
        Ok(None)
    } else {
        lookup_direct(root, parts, trailing_slash)
    }
}

fn lookup_direct(
    root: &Root,
    parts: &[&str],
    trailing_slash: bool,
) -> io::Result<Option<Resolved>> {
    let entry = lookup(root, parts)?;
    Ok(entry.filter(|entry| !trailing_slash || matches!(entry, Resolved::Directory(_))))
}

fn lookup(root: &Root, parts: &[&str]) -> io::Result<Option<Resolved>> {
    match root.entry(parts) {
        Ok(Entry::File(file, meta)) => Ok(Some(Resolved::File(
            file,
            meta,
            parts.last().copied().unwrap_or_default().to_owned(),
        ))),
        Ok(Entry::Directory(dir)) => Ok(Some(Resolved::Directory(dir))),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) || error.raw_os_error() == Some(rustix::io::Errno::LOOP.raw_os_error()) =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

fn decode(path: &str) -> Option<String> {
    if !path.starts_with('/')
        || path.bytes().enumerate().any(|(index, byte)| {
            byte == b'%'
                && !path
                    .as_bytes()
                    .get(index + 1..index + 3)
                    .is_some_and(|pair| pair.iter().all(u8::is_ascii_hexdigit))
        })
    {
        return None;
    }
    let decoded = percent_decode_str(path).decode_utf8().ok()?;
    (!decoded.contains('\0')).then(|| decoded.into_owned())
}

pub(super) fn encode(component: &str) -> String {
    utf8_percent_encode(component, URI_COMPONENT).to_string()
}

pub(super) fn uri_path(parts: &[&str]) -> String {
    let mut result = String::from("/");
    for (index, part) in parts.iter().enumerate() {
        if index > 0 {
            result.push('/');
        }
        result.push_str(&encode(part));
    }
    result
}

fn file_output(
    mut file: File,
    meta: &Metadata,
    name: &str,
    request: &HeaderMap,
    mut status: StatusCode,
) -> io::Result<Output> {
    let size = meta.len();
    let mut len = size;
    let mut headers = HeaderMap::new();
    if status == StatusCode::OK
        && size != 0
        && let Some(value) = request.get(header::RANGE)
    {
        let selected = value.to_str().ok().and_then(|value| range(value, size));
        if let Some((start, end)) = selected {
            file.seek(SeekFrom::Start(start))?;
            len = end - start + 1;
            status = StatusCode::PARTIAL_CONTENT;
            set(
                &mut headers,
                header::CONTENT_RANGE,
                format!("bytes {start}-{end}/{size}"),
            );
        } else {
            // serve-handler keeps the original file's body on an invalid range.
            status = StatusCode::RANGE_NOT_SATISFIABLE;
            set(
                &mut headers,
                header::CONTENT_RANGE,
                format!("bytes */{size}"),
            );
        }
    }
    headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    set(&mut headers, header::CONTENT_LENGTH, len.to_string());
    set(
        &mut headers,
        header::CONTENT_DISPOSITION,
        inline_disposition(name),
    );
    let mime = match Path::new(name)
        .extension()
        .and_then(|extension| extension.to_str())
    {
        Some(extension) if extension.eq_ignore_ascii_case("xml") => Some("application/xml"),
        Some(extension) if extension.eq_ignore_ascii_case("mjs") => Some("text/javascript"),
        _ => mime_guess::from_path(name).first_raw(),
    };
    if let Some(mime) = mime {
        let utf8 = mime.starts_with("text/")
            || matches!(mime, "application/javascript" | "application/json");
        let value = if utf8 {
            format!("{mime}; charset=utf-8")
        } else {
            mime.to_owned()
        };
        set(&mut headers, header::CONTENT_TYPE, value);
    }
    if let Ok(modified) = meta.modified()
        && modified
            .duration_since(std::time::UNIX_EPOCH)
            .is_ok_and(|age| age.as_secs() < 253_402_300_800)
    {
        set(
            &mut headers,
            header::LAST_MODIFIED,
            httpdate::fmt_http_date(modified),
        );
    }
    Ok(Output {
        status,
        headers,
        content: Content::File(file, len),
    })
}

fn set(headers: &mut HeaderMap, name: header::HeaderName, value: String) {
    if let Ok(value) = HeaderValue::from_str(&value) {
        headers.insert(name, value);
    }
}

fn inline_disposition(name: &str) -> String {
    let fallback: String = name
        .chars()
        .map(|c| {
            if c.is_ascii() && !c.is_ascii_control() {
                c
            } else {
                '_'
            }
        })
        .collect();
    let quoted = fallback.replace('\\', "\\\\").replace('"', "\\\"");
    if fallback == name {
        format!("inline; filename=\"{quoted}\"")
    } else {
        format!(
            "inline; filename=\"{quoted}\"; filename*=UTF-8''{}",
            encode(name)
        )
    }
}

fn range(value: &str, size: u64) -> Option<(u64, u64)> {
    let ranges = value.strip_prefix("bytes=")?;
    ranges.split(',').find_map(|value| {
        let (start, end) = value.trim().split_once('-')?;
        if start.is_empty() {
            let suffix = end.parse::<u64>().ok().filter(|suffix| *suffix > 0)?;
            return Some((size.saturating_sub(suffix), size - 1));
        }
        let start = start.parse::<u64>().ok()?;
        let end = if end.is_empty() {
            size - 1
        } else {
            end.parse::<u64>().ok()?.min(size - 1)
        };
        (start <= end).then_some((start, end))
    })
}

fn failure(root: Option<&Root>, status: StatusCode, json: bool) -> Output {
    let (code, message) = match status {
        StatusCode::BAD_REQUEST => ("bad_request", "Bad Request"),
        StatusCode::NOT_FOUND => ("not_found", "The requested path could not be found"),
        _ => ("internal_server_error", "A server error has occurred"),
    };
    if json {
        return Output::bytes(
            status,
            Some(JSON),
            serde_json::json!({
                "error": { "code": code, "message": message }
            })
            .to_string(),
        );
    }
    let page = format!("{}.html", status.as_u16());
    if let Some(root) = root
        && let Ok(Entry::File(file, metadata)) = root.entry(&[&page])
        && let Ok(output) = file_output(file, &metadata, &page, &HeaderMap::new(), status)
    {
        return output;
    }
    Output::bytes(
        status,
        Some(HTML),
        index::error_page(status.as_u16(), message),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, net::SocketAddr, os::unix::fs::symlink};
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    async fn request(
        address: SocketAddr,
        method: &str,
        path: &str,
        headers: &str,
    ) -> (String, String) {
        let mut stream = TcpStream::connect(address).await.unwrap();
        stream.write_all(format!("{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n{headers}\r\n").as_bytes()).await.unwrap();
        let mut response = String::new();
        tokio::time::timeout(Duration::from_secs(5), stream.read_to_string(&mut response))
            .await
            .unwrap()
            .unwrap();
        let (head, body) = response.split_once("\r\n\r\n").unwrap();
        (head.to_ascii_lowercase(), body.into())
    }

    #[tokio::test]
    async fn serves_the_original_static_file_and_directory_flow() {
        let tmp = tempfile::tempdir().unwrap();
        let private = tmp.path().canonicalize().unwrap();
        let selected = private.join("public");
        fs::create_dir(&selected).unwrap();
        fs::create_dir(selected.join("assets")).unwrap();
        fs::write(selected.join("index.html"), "<p>public index</p>").unwrap();
        fs::write(selected.join("about.html"), "<p>about</p>").unwrap();
        fs::write(selected.join("404.html"), "<p>custom missing page</p>").unwrap();
        fs::write(selected.join("assets/你好 space.txt"), "hello world").unwrap();
        fs::write(selected.join("assets/.DS_Store"), "ignore in listings").unwrap();
        fs::write(selected.join("assets/hello.php"), "<?php echo 'static';").unwrap();
        fs::write(selected.join("assets/notes & styles.css"), "html {}").unwrap();
        symlink("about.html", selected.join("shortcut.html")).unwrap();
        let root = Arc::new(Root::open(&selected).unwrap());

        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            loop {
                let (stream, _) = listener.accept().await.unwrap();
                tokio::spawn(connection(stream, root.clone()));
            }
        });

        let (headers, body) = request(address, "GET", "/", "").await;
        assert!(headers.starts_with("http/1.1 200 "));
        assert_eq!(body, "<p>public index</p>");
        for key in ["origin", "headers", "methods"] {
            assert!(headers.contains(&format!("access-control-allow-{key}: *")));
        }
        assert!(headers.contains("content-type: text/html; charset=utf-8"));
        assert!(headers.contains("content-disposition: inline; filename=\"index.html\""));
        assert!(headers.contains("last-modified:"));
        let (headers, body) = request(address, "HEAD", "/", "").await;
        assert!(headers.contains("content-length: 19"));
        assert!(body.is_empty());

        let (headers, _) = request(address, "GET", "/about.html", "").await;
        assert!(headers.starts_with("http/1.1 301 "));
        assert!(headers.contains("location: /about"));
        assert_eq!(
            request(address, "GET", "/about", "").await.1,
            "<p>about</p>"
        );
        assert_eq!(
            request(address, "GET", "/about/", "").await.1,
            "<p>about</p>"
        );

        let encoded = format!("/assets/{}", encode("你好 space.txt"));
        let (headers, _) = request(address, "GET", &format!("{encoded}/"), "").await;
        assert!(headers.starts_with("http/1.1 404 "));
        let (headers, body) = request(address, "GET", &encoded, "Range: bytes=1-3\r\n").await;
        assert!(headers.starts_with("http/1.1 206 "));
        assert!(headers.contains("content-range: bytes 1-3/11"));
        assert!(headers.contains("filename*=utf-8''%e4%bd%a0%e5%a5%bd%20space.txt"));
        assert_eq!(body, "ell");
        let (headers, body) = request(address, "GET", &encoded, "Range: bytes=50-60\r\n").await;
        assert!(headers.starts_with("http/1.1 416 "));
        assert!(headers.contains("content-range: bytes */11"));
        assert_eq!(body, "hello world");

        let (_, html) = request(address, "GET", "/assets/", "").await;
        assert!(html.contains("Index of"));
        assert!(html.contains(&format!("href=\"{encoded}\"")));
        assert!(html.contains("notes &amp; styles.css"));
        let (headers, listing) =
            request(address, "GET", "/assets/", "Accept: application/json\r\n").await;
        assert!(headers.contains("content-type: application/json; charset=utf-8"));
        let listing: serde_json::Value = serde_json::from_str(&listing).unwrap();
        assert_eq!(listing["directory"], "public/assets/");
        assert_eq!(listing["files"][0]["relative"], "/");
        assert!(listing["files"].as_array().unwrap().iter().any(|entry| {
            entry["base"] == "你好 space.txt"
                && entry["dir"] == "/assets"
                && entry["size"] == "11 B"
        }));
        assert!(!listing.to_string().contains(".DS_Store"));
        assert!(!listing.to_string().contains(private.to_str().unwrap()));

        assert_eq!(
            request(address, "GET", "/assets/hello.php", "").await.1,
            "<?php echo 'static';"
        );
        let (headers, body) = request(address, "GET", "/shortcut", "").await;
        assert!(headers.starts_with("http/1.1 404 "));
        assert_eq!(body, "<p>custom missing page</p>");
        let (_, body) = request(address, "GET", "/missing", "Accept: application/json\r\n").await;
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&body).unwrap()["error"]["code"],
            "not_found"
        );
        server.abort();
        let _ = server.await;
    }
}
