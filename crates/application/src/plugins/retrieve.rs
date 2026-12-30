//! PH09. Only called after catalog identity, authorization and API checks.
//! No archive is returned to the unpacker until the whole body is verified.
use super::market::MarketItem;
use flyenv_core::download::request_io;
use flyenv_platform::command::check_active;
use flyenv_shared::{Error, Result};
use reqwest::{Client, Proxy};
use sha2::{Digest, Sha256};
use std::time::Duration;

const MAX_ARCHIVE_BYTES: usize = 250 * 1024 * 1024;

pub(super) fn download(item: &MarketItem, proxy: Option<&str>) -> Result<Vec<u8>> {
    fetch(item, proxy, MAX_ARCHIVE_BYTES)
}

fn too_large() -> Error {
    Error::new("size", "Plugin archive is too large")
}

// reqwest diagnostics may contain a signed package URL or proxy details.
fn network(error: reqwest::Error) -> Error {
    if error.is_timeout() {
        Error::new("timeout", "Plugin download timed out")
    } else {
        Error::new("network", "Plugin download failed")
    }
}

fn fetch(item: &MarketItem, proxy: Option<&str>, limit: usize) -> Result<Vec<u8>> {
    check_active()?;
    if item.sha256.len() != 64 || !item.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Error::new(
            "checksum",
            "Plugin catalog installs require a SHA-256 checksum",
        ));
    }
    let url = reqwest::Url::parse(&item.artifact_url)
        .ok()
        .filter(|url| matches!(url.scheme(), "http" | "https") && url.has_host())
        .ok_or_else(|| Error::new("url", "Plugin sources must use http or https"))?;
    request_io(async {
        let mut builder = if proxy.is_some_and(|p| !p.is_empty()) {
            Client::builder()
        } else {
            flyenv_core::download::client_builder()
        }
        .timeout(Duration::from_secs(120))
        .user_agent("FlyEnv-Native-PoC");
        if let Some(proxy) = proxy.filter(|s| !s.is_empty()) {
            builder = builder.proxy(
                Proxy::all(proxy)
                    .map_err(|_| Error::new("proxy", "Invalid plugin download proxy"))?,
            );
        }
        let client = builder.build().map_err(network)?;
        check_active()?;
        let mut response = client.get(url).send().await.map_err(network)?;
        if !response.status().is_success() {
            return Err(Error::new(
                "network",
                format!("Plugin download failed: {}", response.status().as_u16()),
            ));
        }
        if response.content_length().is_some_and(|n| n > limit as u64) {
            return Err(too_large());
        }

        // Never allocate from an untrusted Content-Length. The streaming
        // bound also applies when there is no declared size.
        let mut bytes = Vec::new();
        let mut digest = Sha256::new();
        while let Some(chunk) = response.chunk().await.map_err(network)? {
            check_active()?;
            if chunk.len() > limit - bytes.len() {
                return Err(too_large());
            }
            bytes
                .try_reserve(chunk.len())
                .map_err(|_| Error::new("memory", "Cannot buffer plugin archive"))?;
            digest.update(&chunk);
            bytes.extend_from_slice(&chunk);
        }
        check_active()?;
        if bytes.is_empty() {
            return Err(Error::new(
                "network",
                "Plugin download has no response body",
            ));
        }
        if !format!("{:x}", digest.finalize()).eq_ignore_ascii_case(&item.sha256) {
            return Err(Error::new(
                "checksum",
                "Plugin checksum verification failed",
            ));
        }
        Ok(bytes)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use flyenv_platform::command::Cancellation;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };

    fn fixture(url: String) -> MarketItem {
        MarketItem {
            id: "test".into(),
            name: "test".into(),
            version: "1.0.0".into(),
            api_version: 1,
            description_en: String::new(),
            description_zh: String::new(),
            author: String::new(),
            artifact_url: url,
            sha256: format!("{:X}", Sha256::digest(b"abcdef")),
            source: "fixture".into(),
            installed: String::new(),
            compatible: true,
            official: false,
            enabled: false,
        }
    }

    fn serve(response: &'static str) -> (String, thread::JoinHandle<String>) {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let worker = thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let mut bytes = [0u8; 4096];
            let mut n = 0;
            while !bytes[..n].windows(4).any(|s| s == b"\r\n\r\n") {
                let read = socket.read(&mut bytes[n..]).unwrap();
                assert!(read > 0);
                n += read;
            }
            socket.write_all(response.as_bytes()).unwrap();
            String::from_utf8_lossy(&bytes[..n])
                .lines()
                .next()
                .unwrap()
                .to_owned()
        });
        (base, worker)
    }

    const BODY: &str = "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n3\r\nabc\r\n3\r\ndef\r\n0\r\n\r\n";

    #[test]
    fn explicit_proxy_receives_the_request_and_split_body_hashes_in_order() -> Result<()> {
        let (proxy, worker) = serve(BODY);
        let item = fixture("http://127.0.0.1:1/package".into());
        assert_eq!(download(&item, Some(&proxy))?, b"abcdef");
        assert_eq!(
            worker.join().unwrap(),
            "GET http://127.0.0.1:1/package HTTP/1.1"
        );
        Ok(())
    }

    #[test]
    fn both_declared_and_streamed_sizes_are_bounded() {
        for (response, limit) in [
            (
                "HTTP/1.1 200 OK\r\nContent-Length: 262144001\r\n\r\n",
                MAX_ARCHIVE_BYTES,
            ),
            (BODY, 5),
        ] {
            let (base, worker) = serve(response);
            assert_eq!(fetch(&fixture(base), None, limit).unwrap_err().code, "size");
            worker.join().unwrap();
        }
        let (base, worker) = serve(BODY);
        assert_eq!(fetch(&fixture(base), None, 6).unwrap(), b"abcdef");
        worker.join().unwrap();
    }

    #[test]
    fn missing_checksum_or_cancellation_prevents_any_request() {
        let mut item = fixture("http://127.0.0.1:1/never".into());
        let token = Cancellation::default();
        token.cancel();
        assert_eq!(
            token.run(|| download(&item, None)).unwrap_err().message,
            "Application is closing"
        );
        for bad in [String::new(), "f".repeat(63), "g".repeat(64)] {
            item.sha256 = bad;
            assert_eq!(download(&item, None).unwrap_err().code, "checksum");
        }
    }

    #[test]
    fn cancellation_closes_a_stalled_response_before_the_request_timeout() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let item = fixture(format!("http://{}/package", listener.local_addr().unwrap()));
        let token = Cancellation::default();
        let cancel = token.clone();
        let worker = thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = std::io::BufReader::new(&socket);
            loop {
                let mut line = String::new();
                assert!(std::io::BufRead::read_line(&mut request, &mut line).unwrap() > 0);
                if line == "\r\n" {
                    break;
                }
            }
            socket
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nabc")
                .unwrap();
            cancel.cancel();
            let mut probe = [0];
            match socket.read(&mut probe) {
                Ok(0) => (),
                Err(error) if error.kind() == std::io::ErrorKind::ConnectionReset => (),
                other => panic!("request was not cancelled: {other:?}"),
            }
        });
        let error = token.run(|| download(&item, None)).unwrap_err();
        worker.join().unwrap();
        assert_eq!(error.message, "Application is closing");
    }

    #[test]
    fn empty_truncated_failed_and_mismatched_downloads_have_private_errors() {
        for (response, expected) in [
            ("HTTP/1.1 204 No Content\r\n\r\n", "network"),
            (
                "HTTP/1.1 403 Forbidden\r\nContent-Length: 6\r\n\r\nsecret",
                "network",
            ),
            (
                "HTTP/1.1 200 OK\r\nContent-Length: 42\r\n\r\nsecret",
                "network",
            ),
            (
                "HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nsecret",
                "checksum",
            ),
        ] {
            let (base, worker) = serve(response);
            let item = fixture(format!("{base}/package?key=secret"));
            let error = download(&item, None).unwrap_err();
            worker.join().unwrap();
            assert_eq!(error.code, expected);
            assert!(!error.message.contains("secret") && !error.message.contains(&base));
        }
    }
}
