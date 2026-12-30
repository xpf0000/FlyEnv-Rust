//! Ordinary checks are read-only. Only the isolated Linux guest test installs the service.
#![cfg(any(target_os = "macos", target_os = "linux"))]
use flyenv_application::AppContext;

#[test]
fn installer_rejects_command_arguments_and_resume_never_creates_a_pty() {
    let home = tempfile::tempdir().unwrap();
    let app = AppContext::open(home.path().into()).unwrap();
    for route in [
        "settings.helperCheck",
        "settings.helperRepair",
        "settings.helperTerminal",
        "hosts.ext.syncAfterHelper",
    ] {
        let body = if route.ends_with("Terminal") {
            r#"{"cols":80,"rows":24,"resumeOnly":false,"command":"other"}"#
        } else {
            r#"{"root":"/tmp/other"}"#
        };
        assert_eq!(
            app.request(route, body).unwrap_err().code,
            "argument",
            "{route}"
        );
    }
    let error = app
        .request(
            "settings.helperTerminal",
            r#"{"cols":80,"rows":24,"resumeOnly":true}"#,
        )
        .unwrap_err();
    assert_eq!(error.message, "terminal.session_missing");
    app.shutdown().unwrap();
}

#[test]
#[ignore = "Read-only. Requires the account's current v51 Helper"]
fn live_helper_check_only() {
    let home = tempfile::tempdir().unwrap();
    let app = AppContext::open(home.path().into()).unwrap();
    for _ in 0..2 {
        assert_eq!(app.request("settings.helperCheck", "{}").unwrap(), "true");
    }
    assert!(!home.path().join("site-network.json").exists());
    app.shutdown().unwrap();
}

#[cfg(target_os = "linux")]
fn port_includes(app: &AppContext, port: u16, pid: u64) -> serde_json::Value {
    let args = serde_json::json!({"port": port.to_string()});
    let rows: serde_json::Value = serde_json::from_str(
        &app.request("tools.ext.getPortPids", &args.to_string())
            .unwrap(),
    )
    .unwrap();
    assert!(
        rows["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["pid"] == pid),
        "port {port} did not include PID {pid}"
    );
    println!("port {port} confirmed through signed tools.getPortPids");
    rows
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "performs a real sudo installation only inside the private, offline systemd test guest"]
fn linux_guest_interactive_install_and_verified_repair() {
    use serde_json::{Value, json};
    use std::{
        fs,
        time::{Duration, Instant},
    };
    assert_eq!(
        fs::read_to_string("/run/flyenv-isolated").unwrap(),
        "VIRTUAL_ONLY\n"
    );
    assert_eq!(
        fs::read_to_string("/etc/hostname").unwrap(),
        "helper-test\n"
    );
    let root = std::path::PathBuf::from("/home/fly/Data");
    let app = AppContext::open(root).unwrap();
    let call = |route: &str, args: Value| -> Value {
        serde_json::from_str(&app.request(route, &args.to_string()).unwrap()).unwrap()
    };
    let start = json!({"cols":98,"rows":30,"resumeOnly":false});
    // The guest may supply a one-boot password for the synthetic account.
    // Don't print an input, a command line or the PTY transcript on this path.
    let input = fs::read_to_string("/guest-ephemeral").ok();
    let answer_prompt = |id: &Value, data: &str| {
        let until = Instant::now() + Duration::from_secs(10);
        let mut received = String::new();
        let mut after = json!(0);
        loop {
            let batch = call("terminal.read", json!({"id":id,"after":after}));
            assert_ne!(batch["finished"], true, "sudo quit before prompting");
            after = batch["next"].clone();
            received.push_str(batch["data"].as_str().unwrap());
            if received.contains("password for fly:") {
                call("terminal.write", json!({"id":id,"data":data}));
                return;
            }
            assert!(Instant::now() < until, "sudo did not prompt");
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    if input.is_some() {
        let first = call("settings.helperTerminal", start.clone());
        let id = &first["id"];
        answer_prompt(id, "\x03");
        let until = Instant::now() + Duration::from_secs(10);
        loop {
            let output = call("terminal.read", json!({"id":id,"after":0}));
            if output["finished"] == true {
                assert_ne!(output["code"], 0);
                assert!(
                    !output["data"]
                        .as_str()
                        .unwrap()
                        .contains("Installed: fixed")
                );
                break;
            }
            assert!(Instant::now() < until);
            std::thread::sleep(Duration::from_millis(20));
        }
        call("terminal.close", json!({"id":id}));
        println!("sudo PTY interruption released the installer and session");
    }
    let opened = call("settings.helperTerminal", start.clone());
    let id = opened["id"].clone();
    assert!(!id.is_null());
    assert_eq!(
        call(
            "settings.helperTerminal",
            json!({"cols":86,"rows":25,"resumeOnly":true})
        )["id"],
        id
    );
    assert_eq!(
        app.request("settings.helperTerminal", &start.to_string())
            .unwrap_err()
            .code,
        "helperBusy"
    );
    if let Some(secret) = &input {
        answer_prompt(&id, &format!("{}\r", secret.trim()));
    }
    let until = Instant::now() + Duration::from_secs(40);
    let mut text = String::new();
    let mut after = json!(0);
    loop {
        let batch = call("terminal.read", json!({"id":id,"after":after}));
        text.push_str(batch["data"].as_str().unwrap());
        if let Some(secret) = &input {
            assert!(!text.contains(secret.trim()), "sudo echoed its input");
        }
        after = batch["next"].clone();
        if batch["finished"] == true {
            assert_eq!(batch["code"], 0);
            assert!(batch["postprocessError"].is_null());
            assert_eq!(batch["canceled"], false);
            break;
        }
        assert!(Instant::now() < until, "timed out waiting for PTY");
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(text.contains("Installed: fixed hosts editing"));
    call("terminal.close", json!({"id":id}));
    assert_eq!(call("settings.helperCheck", json!({})), true);
    assert_eq!(call("settings.helperRepair", json!({})), false);

    // Query through the signed read-only Helper. The separate confirmed
    // terminal may stop only the disposable guest child that was selected.
    use std::os::{fd::OwnedFd, unix::process::ExitStatusExt};
    use std::process::{Command, Stdio};
    let stop_selected = |rows: &Value, pid: u32| {
        let mut action = json!({"cols":88,"rows":25,"resumeOnly":false,
        "stop":{"id":rows["id"],"pids":[pid],"confirmed":false}});
        assert_eq!(
            app.request("tools.ext.portSudo", &action.to_string())
                .unwrap_err()
                .code,
            "argument"
        );
        action["stop"]["confirmed"] = json!(true);
        let session = call("tools.ext.portSudo", action.clone());
        let id = &session["id"];
        action["resumeOnly"] = json!(true);
        assert_eq!(call("tools.ext.portSudo", action.clone())["id"], *id);
        if let Some(secret) = &input {
            answer_prompt(id, &format!("{}\r", secret.trim()));
        }
        let until = Instant::now() + Duration::from_secs(12);
        loop {
            let batch = call("terminal.read", json!({"id":id,"after":0}));
            if let Some(secret) = &input {
                assert!(
                    !batch["data"].as_str().unwrap().contains(secret.trim()),
                    "sudo echoed its input"
                );
            }
            if batch["finished"] == true {
                assert_eq!(batch["code"], 0);
                assert_eq!(batch["canceled"], false);
                break;
            }
            assert!(Instant::now() < until, "timed out waiting for PortKill");
            std::thread::sleep(Duration::from_millis(25));
        }
        call("terminal.close", json!({"id":id}));
        assert!(
            app.request("tools.ext.portSudo", &action.to_string())
                .is_err()
        );
    };
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let address = listener.local_addr().unwrap();
    let port = address.port();
    let mut child = Command::new("/bin/sleep").arg("60").spawn().unwrap();
    let mut sibling = Command::new("/bin/sleep").arg("60").spawn().unwrap();
    let rows = port_includes(&app, port, child.id() as u64);
    let contains = |rows: &Value, pid: u32| {
        rows["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["pid"] == pid)
    };
    // With two children, selecting one leaves its parent half-selected.
    assert!(contains(&rows, sibling.id()));
    assert!(contains(&rows, std::process::id()));
    stop_selected(&rows, child.id());
    assert_eq!(child.wait().unwrap().signal(), Some(9));
    let after = port_includes(&app, port, sibling.id() as u64);
    assert!(!contains(&after, child.id()));
    assert!(contains(&after, std::process::id()));
    assert!(sibling.try_wait().unwrap().is_none());
    assert!(std::net::TcpListener::bind(address).is_err());
    println!("PortKill sudo only terminated the selected test child");
    // Move, do not copy, the only open listener to a separate child. A new
    // query must identify it, and the same port must be reusable on exit.
    let mut owner = Command::new("/bin/sleep")
        .arg("60")
        .stdin(Stdio::from(OwnedFd::from(listener)))
        .spawn()
        .unwrap();
    let moved = port_includes(&app, port, owner.id() as u64);
    assert!(!contains(&moved, std::process::id()));
    stop_selected(&moved, owner.id());
    assert_eq!(owner.wait().unwrap().signal(), Some(9));
    let empty = call("tools.ext.getPortPids", json!({"port":port.to_string()}));
    assert_eq!(empty["rows"], json!([]));
    assert!(sibling.try_wait().unwrap().is_none());
    let _rebound = std::net::TcpListener::bind(address).unwrap();
    sibling.kill().unwrap();
    sibling.wait().unwrap();
    println!("PortKill verified sibling survival, empty re-query and listener rebind");
    app.shutdown().unwrap();
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "real unprivileged Nginx in the private systemd guest only"]
fn linux_guest_nginx_low_port_and_ordinary_restart() {
    use serde_json::{Value, json};
    use std::{
        fs,
        io::{Read, Write},
        net::TcpStream,
        time::Duration,
    };
    assert_eq!(
        fs::read_to_string("/run/flyenv-isolated").unwrap(),
        "VIRTUAL_ONLY\n"
    );
    assert_eq!(
        fs::read_to_string("/etc/hostname").unwrap(),
        "helper-test\n"
    );
    let app = AppContext::open("/home/fly/Data".into()).unwrap();
    let call = |method: &str, args: Value| -> Value {
        let value = app
            .request(method, &args.to_string())
            .unwrap_or_else(|err| panic!("{method} {err:?}"));
        serde_json::from_str(&value).unwrap()
    };
    let dirs = json!(["/usr/sbin"]);
    call(
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":"nginx","dirs":dirs}]}),
    );
    let bin = "/usr/sbin/nginx";
    call(
        "nginxPreferences.save",
        json!({"selected":bin,"dirs":dirs,"notes":{}}),
    );
    let mut config = call("nginx.configRead", json!({}));
    let mut state = Value::Null;
    for (port, capabilities) in [(81, "0000000000000400"), (18088, "0000000000000000")] {
        let text = include_str!("../../modules/nginx/src/nginx.conf")
            .replace(":18088", &format!(":{port}"));
        config = call(
            "nginx.configSave",
            json!({"text":text,"revision":config["revision"]}),
        );
        let previous = state["pid"].clone();
        state = if state.is_null() {
            call("nginx.start", json!({"bin":bin}))
        } else {
            call(
                "nginx.restartSaved",
                json!({"bin":bin,"generation":state["generation"]}),
            )
        };
        assert_eq!(state["state"], "running", "{state}");
        let pid = state["pid"].as_u64().unwrap();
        assert_ne!(previous, pid);
        let status = fs::read_to_string(format!("/proc/{pid}/status")).unwrap();
        assert!(
            status.contains(&format!("CapEff:\t{capabilities}\n")),
            "{status}"
        );
        assert!(status.contains("Uid:\t1000\t1000\t1000\t1000\n"));
        let mut client = TcpStream::connect(("127.0.0.1", port)).unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        client
            .write_all(b"GET / HTTP/1.0\r\nHost: localhost\r\n\r\n")
            .unwrap();
        let mut output = String::new();
        client.read_to_string(&mut output).unwrap();
        assert!(output.ends_with("FlyEnv Native PoC\n"), "{output}");
        port_includes(&app, port, pid);
        println!("nginx application control port {port} CapEff={capabilities} HTTP OK");
    }
    assert!(TcpStream::connect(("127.0.0.1", 81)).is_err());
    assert_eq!(call("nginx.stop", json!({}))["state"], "stopped");
    assert!(TcpStream::connect(("127.0.0.1", 18088)).is_err());
    app.shutdown().unwrap();
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires the private systemd guest and its disposable trust store"]
fn linux_guest_site_automatic_certificate_trust() {
    use serde_json::{Value, json};
    use std::{fs, path::Path, process::Command};
    assert_eq!(
        fs::read_to_string("/run/flyenv-isolated").unwrap(),
        "VIRTUAL_ONLY\n"
    );
    assert_eq!(
        fs::read_to_string("/etc/hostname").unwrap(),
        "helper-test\n"
    );
    let root = Path::new("/home/fly/Data");
    let anchor = Path::new("/usr/local/share/ca-certificates/FlyEnv-Root-CA.crt");
    assert!(!anchor.try_exists().unwrap());
    let app = AppContext::open(root.into()).unwrap();
    let call = |method: &str, args: Value| -> Value {
        let value = app
            .request(method, &args.to_string())
            .unwrap_or_else(|err| panic!("{method} {err:?}"));
        serde_json::from_str(&value).unwrap()
    };
    let before = call("hosts.ext.sites", json!({}));
    let project = root.join("helper-test-site");
    fs::create_dir_all(&project).unwrap();
    let site = json!({"name":"helper-ca.test","alias":"alias.helper-ca.test","root":project,"httpPort":18081,"httpsPort":18443,
        "useSsl":true,"autoSsl":true,"cert":"","key":"","phpBin":null});
    let saved = call(
        "hosts.ext.saveSite",
        json!({"revision":before["revision"],"site":site}),
    );
    let row = &saved["items"][0];
    assert_eq!(row["name"], "helper-ca.test");
    assert!(!anchor.exists(), "non-interactive saves stay private");
    let edit = |list: &Value, site: &Value| {
        call(
            "hosts.ext.saveSite",
            json!({"revision":list["revision"],"id":row["id"],"site":site,"trustCertificate":true}),
        )
    };
    let existing = edit(&saved, &site);
    assert_eq!(existing["items"][0]["cert"], row["cert"]);
    assert!(!anchor.exists(), "reusing a leaf must not trigger import");
    let mut expanded = site.clone();
    expanded["alias"] = json!("alias.helper-ca.test renewed.helper-ca.test");
    let updated = edit(&existing, &expanded);
    assert_ne!(updated["items"][0]["cert"], row["cert"]);
    assert_eq!(updated["certificateError"], Value::Null);
    let anchor_bytes = fs::read(anchor).unwrap();
    assert_eq!(
        anchor_bytes,
        fs::read(root.join("hosts/certificates/authority/FlyEnv-Root-CA.crt")).unwrap()
    );
    assert!(!String::from_utf8(anchor_bytes).unwrap().contains("PRIVATE"));
    let leaf = updated["items"][0]["cert"].as_str().unwrap();
    let verify = Command::new("/usr/bin/openssl")
        .args([
            "verify",
            "-verify_hostname",
            "renewed.helper-ca.test",
            "-CAfile",
            "/etc/ssl/certs/ca-certificates.crt",
            leaf,
        ])
        .output()
        .unwrap();
    assert!(
        verify.status.success(),
        "{}",
        String::from_utf8_lossy(&verify.stderr)
    );
    use std::os::unix::fs::MetadataExt;
    let first = anchor.metadata().unwrap().ino();
    let unchanged = edit(&updated, &expanded);
    assert_eq!(unchanged["items"][0]["cert"], updated["items"][0]["cert"]);
    let again = edit(&unchanged, &site);
    assert_eq!(again["certificateError"], Value::Null);
    assert_eq!(
        first,
        anchor.metadata().unwrap().ino(),
        "already trusted root was replaced"
    );
    app.shutdown().unwrap();
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires the isolated, offline systemd guest and its disposable Pure-FTPd unit"]
fn linux_guest_pure_ftpd_accounts_and_owned_service() {
    use serde_json::{Value, json};
    use std::{
        fs,
        io::{BufRead, BufReader, Write},
        net::TcpStream,
        path::Path,
        time::Duration,
    };
    assert_eq!(
        fs::read_to_string("/run/flyenv-isolated").unwrap(),
        "VIRTUAL_ONLY\n"
    );
    assert_eq!(
        fs::read_to_string("/etc/hostname").unwrap(),
        "helper-test\n"
    );
    let root = Path::new("/home/fly/Data");
    let app = AppContext::open(root.into()).unwrap();
    let call = |method: &str, args: Value| -> Value {
        let value = app
            .request(method, &args.to_string())
            .unwrap_or_else(|err| panic!("{method} {err:?}"));
        serde_json::from_str(&value).unwrap()
    };
    let dirs = json!(["/usr/sbin"]);
    let bin = "/usr/sbin/pure-ftpd";
    let found = call(
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":"pure-ftpd","dirs":dirs}]}),
    );
    assert!(found.to_string().contains(bin), "{found}");
    call(
        "pure-ftpdPreferences.save",
        json!({"selected":bin,"dirs":dirs,"notes":{}}),
    );
    let config = call("pure-ftpd.configRead", json!({}));
    let text = config["text"]
        .as_str()
        .unwrap()
        .replace("0.0.0.0,21", "127.0.0.1,2121");
    call(
        "pure-ftpd.configSave",
        json!({"text":text,"revision":config["revision"]}),
    );
    let accounts = || call("pure-ftpd.ext.accounts", json!({}));
    assert_eq!(accounts()["port"], 2121);
    let home = root.join("ftp-user");
    fs::create_dir_all(&home).unwrap();
    let account = |editing: bool| {
        let pass = call("pure-ftpd.ext.password", json!({}));
        let item = json!({"user":"guestfixture","pass":pass,"dir":home});
        assert_eq!(
            call(
                "pure-ftpd.ext.save",
                json!({"bin":bin,"revision":accounts()["revision"],"editing":editing,"item":item})
            ),
            true
        );
        pass.as_str().unwrap().to_owned()
    };
    let original = account(false);
    let state = call("pure-ftpd.start", json!({"bin":bin}));
    assert_eq!(state["state"], "running");
    let status = call("pure-ftpd.status", json!({}));
    assert_eq!(status["state"], "running", "{status}");
    assert_eq!(state["pid"], status["pid"]);
    let login = |password: &str, expected: &str| {
        let mut connection = TcpStream::connect(("127.0.0.1", 2121)).unwrap();
        connection
            .set_read_timeout(Some(Duration::from_secs(12)))
            .unwrap();
        let mut replies = BufReader::new(connection.try_clone().unwrap());
        let mut check = |code: &str| {
            loop {
                let mut response = String::new();
                assert!(
                    replies.read_line(&mut response).unwrap() > 0,
                    "FTP reply missing"
                );
                if response.as_bytes().get(3) == Some(&b' ') {
                    assert!(
                        response.starts_with(code),
                        "expected {code}, got {response}"
                    );
                    break;
                }
            }
        };
        check("220");
        connection.write_all(b"USER guestfixture\r\n").unwrap();
        check("331");
        write!(connection, "PASS {password}\r\n").unwrap();
        check(expected);
        let _ = connection.write_all(b"QUIT\r\n");
    };
    login(&original, "230");
    let changed = account(true);
    assert!(changed != original);
    login(&original, "530");
    login(&changed, "230");
    assert_eq!(
        call(
            "pure-ftpd.ext.remove",
            json!({"bin":bin,"revision":accounts()["revision"],"user":"guestfixture"})
        ),
        true
    );
    login(&changed, "530");
    eprintln!("FTP account lifecycle 230 -> 530/230 -> 530");
    assert_eq!(accounts()["users"], json!([]));
    assert_eq!(call("pure-ftpd.stop", json!({}))["state"], "stopped");
    assert!(TcpStream::connect(("127.0.0.1", 2121)).is_err());
    app.shutdown().unwrap();
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires the isolated, offline systemd guest with Linux Numa 0.25.4"]
fn linux_guest_numa_low_and_ordinary_port() {
    use serde_json::{Value, json};
    use std::{fs, io::Write, net::TcpStream, time::Duration};
    assert_eq!(
        fs::read_to_string("/run/flyenv-isolated").unwrap(),
        "VIRTUAL_ONLY\n"
    );
    assert_eq!(
        fs::read_to_string("/etc/hostname").unwrap(),
        "helper-test\n"
    );
    let app = AppContext::open("/home/fly/Data".into()).unwrap();
    let call = |method: &str, args: Value| -> Value {
        let value = app
            .request(method, &args.to_string())
            .unwrap_or_else(|err| panic!("{method} {err:?}"));
        serde_json::from_str(&value).unwrap()
    };
    let bin = "/usr/local/bin/numa";
    let dirs = json!(["/usr/local/bin"]);
    let list = call(
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":"numa","dirs":dirs}]}),
    );
    assert!(list.to_string().contains("0.25.4"), "{list}");
    call(
        "numaPreferences.save",
        json!({"selected":bin,"dirs":dirs,"notes":{}}),
    );
    let mut config = call("numa.configRead", json!({}));
    let original = config["text"].as_str().unwrap().to_string();
    for (port, mask) in [(53, "0000000000000400"), (10553, "0000000000000000")] {
        let text = original
            .replace("0.0.0.0:53", &format!("127.0.0.1:{port}"))
            .replace("api_port = 5380", "api_port = 15380")
            .replace("enabled = true", "enabled = false")
            .replace("9.9.9.9", "127.0.0.1")
            + "\n[dot]\nenabled = false\n";
        config = call(
            "numa.configSave",
            json!({"text":text,"revision":config["revision"]}),
        );
        let status = call("numa.start", json!({"bin":bin}));
        assert_eq!(status["state"], "running", "{status}");
        let pid = status["pid"].as_u64().unwrap();
        let info = fs::read_to_string(format!("/proc/{pid}/status")).unwrap();
        assert!(info.contains("Uid:\t1000\t1000\t1000\t1000"));
        assert!(info.contains(&format!("CapEff:\t{mask}")));
        assert_eq!(call("numa.ext.webUrl", json!({})), "http://127.0.0.1:15380");
        let mut client = TcpStream::connect(("127.0.0.1", 15380)).unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        client
            .write_all(b"GET / HTTP/1.0\r\nHost: localhost\r\n\r\n")
            .unwrap();
        use std::io::Read;
        let mut prefix = [0; 5];
        client.read_exact(&mut prefix).unwrap();
        assert_eq!(&prefix, b"HTTP/");
        drop(client);
        let bound = || {
            fs::read_to_string("/proc/net/udp")
                .unwrap()
                .lines()
                .any(|line| {
                    line.split_whitespace().nth(1) == Some(format!("0100007F:{port:04X}").as_str())
                })
        };
        assert!(bound(), "Numa did not bind the DNS socket on {port}");
        port_includes(&app, port, pid);
        println!("Numa API responded, DNS port {port}, CapEff={mask}");
        assert_eq!(call("numa.stop", json!({}))["state"], "stopped");
        assert!(TcpStream::connect(("127.0.0.1", 15380)).is_err());
        assert!(!bound());
    }
    app.shutdown().unwrap();
}

#[cfg(target_os = "linux")]
#[path = "helper/linux_web.rs"]
mod linux_web;
