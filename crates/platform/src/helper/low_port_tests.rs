use super::*;
use std::{fs, net::TcpStream, thread};

fn check_credentials(pid: u32) {
    let status = fs::read_to_string(format!("/proc/{pid}/status")).unwrap();
    for line in [
        "Uid:\t1000\t1000\t1000\t1000",
        "Gid:\t1000\t1000\t1000\t1000",
        "CapEff:\t0000000000000400",
        "CapAmb:\t0000000000000400",
        "NoNewPrivs:\t1",
    ] {
        assert!(status.lines().any(|s| s == line), "{line} in {status}");
    }
}

fn wait_until(mut done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(6));
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
#[ignore = "real signed low-port launches in the private offline systemd guest only"]
fn linux_guest_signed_foreground_services() {
    assert_eq!(
        fs::read_to_string("/run/flyenv-isolated").unwrap(),
        "VIRTUAL_ONLY\n"
    );
    assert_eq!(crate::helper::Endpoint::system().account(), 1000);
    assert!(required([0, 81, 1024]));
    assert!(!required([0, 1024, 65535]));
    assert!(denied(
        81,
        &std::net::TcpListener::bind(("127.0.0.1", 81)).unwrap_err()
    ));
    let dir = Path::new("/home/fly/Data/服务 test");
    fs::create_dir_all(dir.join("logs")).unwrap();
    let config = dir.join("nginx.conf");
    fs::write(
        &config,
        r#"events {}
http {
    access_log off;
    client_body_temp_path client;
    proxy_temp_path proxy;
    fastcgi_temp_path fcgi;
    uwsgi_temp_path uwsgi;
    scgi_temp_path scgi;
    server { listen 127.0.0.1:81; location / { return 200 ok; } }
}
"#,
    )
    .unwrap();
    let receipt = dir.join("child");
    let log = dir.join("output");
    let error_log = dir.join("logs/error.log");
    for engine in [
        Engine::Nginx,
        Engine::Apache,
        Engine::Caddy,
        Engine::FrankenPhp,
        Engine::Tomcat,
    ] {
        let (bin, port) = match engine {
            Engine::Nginx => ("/usr/sbin/nginx", 81),
            Engine::Apache => ("/fixture/httpd", 82),
            Engine::Caddy => ("/fixture/caddy", 82),
            Engine::FrankenPhp => ("/fixture/frankenphp", 82),
            Engine::Tomcat => ("/fixture/catalina.sh", 82),
            Engine::Numa => unreachable!("real Numa is verified by the application test"),
        };
        let mut command = Command::new(bin);
        command.current_dir(dir);
        match engine {
            Engine::Nginx => {
                command
                    .arg("-p")
                    .arg(dir)
                    .arg("-e")
                    .arg(&error_log)
                    .arg("-c")
                    .arg(&config)
                    .args([
                        "-g",
                        "pid logs/nginx.pid; error_log logs/error.log; daemon off;",
                    ]);
            }
            Engine::Apache => {
                command
                    .arg("-d")
                    .arg(dir)
                    .arg("-f")
                    .arg(dir.join("httpd.conf"))
                    .args(["-D", "FOREGROUND"]);
            }
            Engine::Caddy | Engine::FrankenPhp => {
                command
                    .args(["run", "--config"])
                    .arg(dir.join("caddy.json"));
                if matches!(engine, Engine::FrankenPhp) {
                    command.arg("--pidfile").arg(dir.join("engine.pid"));
                }
            }
            Engine::Numa => unreachable!(),
            Engine::Tomcat => {
                command.arg("run").env("CATALINA_BASE", dir);
            }
        }
        let stdout = File::create(&log).unwrap();
        let stderr = File::create(&error_log).unwrap();
        // Advertise a high port. The fixture's real bind(82) fails as the
        // ordinary user and only the signed retry can open it. One launcher
        // chooses exit 0, the other exits with an error.
        let retry = matches!(engine, Engine::Apache | Engine::FrankenPhp);
        let mut child = start(
            engine,
            [if retry { 8082 } else { port }],
            &command,
            &stdout,
            &stderr,
            &receipt,
        )
        .unwrap_or_else(|e| panic!("{bin} {e:?} {:?}", fs::read_to_string(&error_log)));
        let pid = fs::read_to_string(&receipt)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert!(child.owns_group_member(pid));
        assert!(!child.owns_group_member(std::process::id()));
        assert!(child.terminate_member(std::process::id()).is_err());
        assert!(child.try_wait().unwrap().is_none());
        check_credentials(pid);
        let mut socket = TcpStream::connect(("127.0.0.1", port)).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut result = String::new();
        if port == 81 {
            socket.write_all(b"GET / HTTP/1.0\r\n\r\n").unwrap();
            socket.read_to_string(&mut result).unwrap();
            assert!(result.starts_with("HTTP/1.1 200") || result.starts_with("HTTP/1.0 200"));
            assert!(result.ends_with("ok"));
        } else {
            socket.read_to_string(&mut result).unwrap();
            assert_eq!(result, "ok\n");
            assert_eq!(fs::read_to_string(&log).unwrap(), "listener ready\n");
            let diagnostic = fs::read_to_string(&error_log).unwrap();
            assert_eq!(
                diagnostic.matches("bind: permission denied").count(),
                usize::from(retry),
                "{diagnostic}"
            );
            assert!(
                diagnostic.ends_with("listener diagnostic\n"),
                "{diagnostic}"
            );
        }
        if matches!(engine, Engine::Tomcat) {
            assert_eq!(child.supervised_loopback_listener(pid, 82), Some(true));
            assert_eq!(child.supervised_loopback_listener(pid, 81), Some(false));
            assert_eq!(
                child.supervised_loopback_listener(std::process::id(), 82),
                Some(false)
            );
        }
        if matches!(engine, Engine::FrankenPhp) {
            drop(child);
        } else {
            match engine {
                Engine::Nginx => child.request_stop::<io::Error>(|| unreachable!()).unwrap(),
                Engine::Caddy => child.interrupt_member(pid).unwrap(),
                _ => child.terminate_member(pid).unwrap(),
            }
            wait_until(|| child.try_wait().unwrap().is_some());
            let exit = child.try_wait().unwrap().unwrap();
            assert_eq!(exit.success(), port == 81, "{exit}");
            assert!(!child.owns_group_member(pid));
        }
        wait_until(|| TcpStream::connect(("127.0.0.1", port)).is_err());
        println!("verified {bin} port {port} unprivileged identity, output and retirement");
    }
    let mut outside = Command::new("/fixture/catalina.sh");
    outside
        .current_dir("/tmp")
        .arg("run")
        .env("CATALINA_BASE", "/tmp");
    let log_file = File::create(log).unwrap();
    assert!(launch(Engine::Tomcat, &outside, &log_file, &log_file, &receipt).is_err());
}

#[test]
fn only_this_attempts_stderr_can_request_helper() {
    let directory = tempfile::tempdir().unwrap();
    let receipt = directory.path().join("service.pid");
    for (script, retry) in [
        ("exit 0", false),
        ("exit 1", false),
        ("echo 'listen: permission denied'; exit 1", false),
        (
            "echo 'listen: permission denied'; echo 'bad config' >&2; exit 0",
            false,
        ),
        ("echo 'bind: address already in use' >&2; exit 1", false),
        ("echo 'bind: permission denied' >&2; exit 0", true),
        ("echo 'OPERATION NOT PERMITTED: LISTEN' >&2; exit 1", true),
        (
            "printf '%08190d' 0 >&2; printf 'bind%0300dpermission denied' 0 >&2; exit 1",
            true,
        ),
        ("printf 'bind%0301dpermission denied' 0 >&2; exit 1", false),
    ] {
        let mut command = Command::new("/bin/sh");
        command.current_dir(directory.path()).args(["-c", script]);
        let mut file = tempfile::tempfile().unwrap();
        writeln!(file, "historical listen bind: permission denied").unwrap();
        let result = ordinary(Engine::Apache, &command, &file, &file, &receipt).unwrap();
        assert_eq!(result.is_none(), retry, "{script}");
        use std::io::Seek;
        file.rewind().unwrap();
        let mut text = String::new();
        file.read_to_string(&mut text).unwrap();
        assert!(text.starts_with("historical listen bind: permission denied\n"));
        if script.contains("echo ") {
            assert!(text.lines().count() >= 2, "{text}");
        }
    }
}

#[test]
fn a_closed_log_still_drains_stderr_after_startup() -> io::Result<()> {
    let log = File::open("/dev/null")?;
    let (mut writer, done) = observe_stderr(&log, std::sync::Weak::new())?;
    // A read-only descriptor simulates a failed destination. Outlive the
    // startup observer and write substantially more than the pipe holds.
    for _ in 0..512 {
        writer.write_all(&[b'x'; 8192])?;
    }
    drop(writer);
    assert!(matches!(
        done.recv_timeout(std::time::Duration::from_secs(3)),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected)
    ));
    Ok(())
}

#[test]
fn a_closed_log_does_not_hide_a_bind_denial_during_startup() -> io::Result<()> {
    let observer = std::sync::Arc::new(());
    let log = File::open("/dev/null")?;
    let (mut writer, done) = observe_stderr(&log, std::sync::Arc::downgrade(&observer))?;
    writer.write_all(b"bind: Permission denied")?;
    drop(writer);
    assert_eq!(
        done.recv_timeout(std::time::Duration::from_secs(3)),
        Ok(true)
    );
    Ok(())
}
