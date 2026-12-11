//! Only the private pool's built-in FastCGI ping endpoint is requested.
use std::{
    io::{self, Read, Write},
    os::unix::net::UnixStream,
    path::Path,
    time::Duration,
};

fn record(w: &mut UnixStream, kind: u8, body: &[u8]) -> io::Result<()> {
    let len = (body.len() as u16).to_be_bytes();
    w.write_all(&[1, kind, 0, 1, len[0], len[1], 0, 0])?;
    w.write_all(body)
}
pub(super) fn ping(socket: &Path) -> io::Result<bool> {
    let mut stream = UnixStream::connect(socket)?;
    stream.set_read_timeout(Some(Duration::from_millis(350)))?;
    stream.set_write_timeout(Some(Duration::from_millis(350)))?;
    record(&mut stream, 1, &[0, 1, 0, 0, 0, 0, 0, 0])?;
    let mut params = Vec::new();
    for (name, value) in [
        ("REQUEST_METHOD", "GET"),
        ("SCRIPT_NAME", "/flyenv-fpm-ping"),
        ("SCRIPT_FILENAME", "/flyenv-fpm-ping"),
        ("REQUEST_URI", "/flyenv-fpm-ping"),
    ] {
        params.extend([name.len() as u8, value.len() as u8]);
        params.extend(name.bytes());
        params.extend(value.bytes());
    }
    record(&mut stream, 4, &params)?;
    record(&mut stream, 4, &[])?;
    record(&mut stream, 5, &[])?;
    let mut response = Vec::new();
    for _ in 0..16 {
        let mut header = [0; 8];
        stream.read_exact(&mut header)?;
        if header[0] != 1 || header[2..4] != [0, 1] {
            return Ok(false);
        }
        let length = u16::from_be_bytes([header[4], header[5]]) as usize;
        if length > 8192 {
            return Ok(false);
        }
        let mut chunk = vec![0; length + header[6] as usize];
        stream.read_exact(&mut chunk)?;
        match header[1] {
            6 => response.extend_from_slice(&chunk[..length]),
            3 => {
                return Ok(length == 8
                    && chunk[..5] == [0; 5]
                    && response.ends_with(b"\r\n\r\nflyenv-ready"));
            }
            _ => {}
        }
    }
    Ok(false)
}
