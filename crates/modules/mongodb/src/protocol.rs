//! Bounded MongoDB OP_MSG ping on the already connected, kernel-attested Unix socket.
#[cfg(unix)]
pub(super) fn ping(path: &std::path::Path, pid: u32) -> std::io::Result<bool> {
    use std::{
        io::{Read, Write},
        os::unix::net::UnixStream,
        time::Duration,
    };
    let mut stream = UnixStream::connect(path)?;
    let deadline = Some(Duration::from_millis(350));
    stream.set_read_timeout(deadline)?;
    stream.set_write_timeout(deadline)?;
    if flyenv_platform::process::local_peer_pid(&stream)? != pid {
        return Ok(false);
    }
    let mut doc = vec![0; 4];
    doc.extend_from_slice(b"\x10ping\0");
    doc.extend_from_slice(&1i32.to_le_bytes());
    doc.extend_from_slice(b"\x02$db\0");
    doc.extend_from_slice(&6i32.to_le_bytes());
    doc.extend_from_slice(b"admin\0\0");
    let doc_len = doc.len() as i32;
    doc[..4].copy_from_slice(&doc_len.to_le_bytes());
    const ID: i32 = 1;
    for word in [doc_len + 21, ID, 0, 2013, 0] {
        stream.write_all(&word.to_le_bytes())?;
    }
    stream.write_all(&[0])?;
    stream.write_all(&doc)?;
    let mut header = [0; 16];
    stream.read_exact(&mut header)?;
    let (words, _) = header.as_chunks::<4>();
    let length = i32::from_le_bytes(words[0]);
    if !(21..=65536).contains(&length)
        || i32::from_le_bytes(words[2]) != ID
        || i32::from_le_bytes(words[3]) != 2013
    {
        return Ok(false);
    }
    let mut body = vec![0; length as usize - 16];
    stream.read_exact(&mut body)?;
    if !(body.len() >= 22 && body[..5] == [0; 5] && body.last() == Some(&0)) {
        return Ok(false);
    }
    let bson_len = i32::from_le_bytes([body[5], body[6], body[7], body[8]]);
    Ok(
        bson_len == length - 21
            && &body[9..13] == b"\x01ok\0"
            && body[13..21] == 1f64.to_le_bytes(),
    )
}
