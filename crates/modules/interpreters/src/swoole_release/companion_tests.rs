use super::*;
use std::{
    io::{BufRead, BufReader},
    net::TcpListener,
    sync::atomic::{AtomicBool, Ordering},
    thread,
};

#[test]
fn companions_fetch_only_missing_files_in_order_and_keep_independent_successes() {
    let rt = runtime().unwrap();
    let http = Client::builder().no_proxy().build().unwrap();
    for (present, failures, expected) in [
        (3, 0, vec![]),
        (1, 0, vec!["/ca"]),
        (2, 0, vec!["/composer"]),
        (0, 0, vec!["/composer", "/ca"]),
        (0, 1, vec!["/composer", "/ca"]),
        (0, 2, vec!["/composer", "/ca"]),
        (0, 3, vec!["/composer", "/ca"]),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let files = [
            (1, "composer", "__HALT_COMPILER();"),
            (2, "cacert.pem", "-----BEGIN CERTIFICATE-----"),
        ];
        for (bit, name, _) in files {
            if present & bit != 0 {
                fs::write(root.join(name), "existing").unwrap();
            }
        }
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        socket.set_nonblocking(true).unwrap();
        let url = format!("http://{}", socket.local_addr().unwrap());
        let done = AtomicBool::new(false);
        let (result, calls) = thread::scope(|scope| {
            let server = scope.spawn(|| {
                let mut calls = Vec::new();
                while !done.load(Ordering::Acquire) {
                    let (mut stream, _) = match socket.accept() {
                        Ok(conn) => conn,
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(2));
                            continue;
                        }
                        Err(error) => panic!("{error}"),
                    };
                    stream.set_nonblocking(false).unwrap();
                    let mut lines = BufReader::new(&stream).lines();
                    let request = lines.next().unwrap().unwrap();
                    for line in lines {
                        if line.unwrap().is_empty() { break }
                    }
                    let route = request.split_whitespace().nth(1).unwrap();
                    calls.push(route.to_owned());
                    let (bit, _, body) = match route {
                        "/composer" => files[0],
                        "/ca" => files[1],
                        _ => panic!("{route}"),
                    };
                    let status = if failures & bit != 0 { "503 Unavailable" } else { "200 OK" };
                    write!(stream, "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap();
                }
                calls
            });
            let result = rt.block_on(prepare_companions(
                &http,
                &root,
                &format!("{url}/composer"),
                &format!("{url}/ca"),
            ));
            done.store(true, Ordering::Release);
            (result, server.join().unwrap())
        });
        assert_eq!(calls, expected);
        let message = result.err().map(|e| e.message).unwrap_or_default();
        for (bit, name, body) in files {
            let path = root.join(name);
            let failed = failures & bit != 0;
            assert_eq!(
                message.contains(if bit == 1 { "Composer:" } else { "cacert.pem:" }),
                failed,
                "{message}"
            );
            if failed {
                assert!(!path.exists());
            } else {
                assert_eq!(
                    fs::read_to_string(path).unwrap(),
                    if present & bit != 0 { "existing" } else { body }
                );
            }
        }
    }
}
