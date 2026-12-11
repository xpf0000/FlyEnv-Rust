//! Sign a read-only S3 request only after verifying that the socket belongs to the supervised child.
use super::*;
use chrono::Utc;
use flyenv_core::web_panel::owned_connection;
use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Read, Write};
const EMPTY_HASH: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
fn hmac(key: &[u8], msg: &str) -> Vec<u8> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(msg.as_bytes());
    mac.finalize().into_bytes().to_vec()
}
fn hex(data: impl AsRef<[u8]>) -> String {
    data.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}
fn get(pid: u32, port: u16, path: &str, headers: &str, console: bool) -> Result<()> {
    let mut http = owned_connection(pid, port)?;
    write!(
        http,
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n{headers}Connection: close\r\n\r\n"
    )?;
    let mut reader = BufReader::new(http.take(32768));
    let mut status = String::new();
    reader.read_line(&mut status)?;
    if status.split_whitespace().nth(1) != Some("200") {
        return Err(Error::new(
            "ready",
            "MinIO did not accept the readiness request",
        ));
    }
    if console {
        let mut body = String::new();
        reader.read_to_string(&mut body)?;
        if !body.to_ascii_lowercase().contains("<html") {
            return Err(Error::new("ready", "MinIO Console HTML was unavailable"));
        }
    }
    Ok(())
}
pub fn ready(pid: u32, settings: &settings::Settings) -> Result<()> {
    let port = settings.api;
    get(pid, port, "/minio/health/ready", "", false)?;
    let now = Utc::now();
    let date = now.format("%Y%m%d").to_string();
    let timestamp = now.format("%Y%m%dT%H%M%SZ").to_string();
    let names = "host;x-amz-content-sha256;x-amz-date";
    let canonical = format!(
        "GET\n/\n\nhost:127.0.0.1:{port}\nx-amz-content-sha256:{EMPTY_HASH}\nx-amz-date:{timestamp}\n\n{names}\n{EMPTY_HASH}"
    );
    let scope = format!("{date}/us-east-1/s3/aws4_request");
    let signed = format!(
        "AWS4-HMAC-SHA256\n{timestamp}\n{scope}\n{}",
        hex(Sha256::digest(canonical.as_bytes()))
    );
    let key = hmac(format!("AWS4{}", settings.password).as_bytes(), &date);
    let key = hmac(&hmac(&hmac(&key, "us-east-1"), "s3"), "aws4_request");
    let signature = hex(hmac(&key, &signed));
    let headers = format!(
        "x-amz-content-sha256: {EMPTY_HASH}\r\nx-amz-date: {timestamp}\r\nAuthorization: AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders={names}, Signature={signature}\r\n",
        settings.user
    );
    get(pid, port, "/", &headers, false)?;
    if let Some(console) = settings.console {
        get(pid, console, "/", "", true)?;
    }
    Ok(())
}
