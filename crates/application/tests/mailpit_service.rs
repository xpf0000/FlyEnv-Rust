//! Capture fixture mail through both real Mailpit versions, using only owned loopback listeners.
#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::Duration,
};

fn call(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}
fn http(port: u16, path: &str) -> String {
    let mut socket = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    write!(
        socket,
        "GET {path} HTTP/1.0\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut response = String::new();
    socket.read_to_string(&mut response).unwrap();
    assert!(
        response.starts_with("HTTP/1.0 200") || response.starts_with("HTTP/1.1 200"),
        "{path}: {response}"
    );
    response.split_once("\r\n\r\n").unwrap().1.into()
}
fn deliver(port: u16, subject: &str) {
    let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let mut reader = BufReader::new(stream);
    for (command, code) in [
        ("", "220"),
        ("EHLO fixture.local\r\n", "250"),
        ("MAIL FROM:<sender@fixture.invalid>\r\n", "250"),
        ("RCPT TO:<receiver@fixture.invalid>\r\n", "250"),
        ("DATA\r\n", "354"),
        (
            &format!(
                "From: sender@fixture.invalid\r\nTo: receiver@fixture.invalid\r\nSubject: {subject}\r\n\r\nPrivate fixture {subject}\r\n.\r\n"
            ),
            "250",
        ),
        ("QUIT\r\n", "221"),
    ] {
        if !command.is_empty() {
            reader.get_mut().write_all(command.as_bytes()).unwrap();
        }
        loop {
            let mut raw = String::new();
            reader.read_line(&mut raw).unwrap();
            assert!(raw.starts_with(code), "{raw}");
            if raw.as_bytes().get(3) != Some(&b'-') {
                break;
            }
        }
    }
}
fn free_ports() -> (u16, u16) {
    let web = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let smtp = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    (
        web.local_addr().unwrap().port(),
        smtp.local_addr().unwrap().port(),
    )
}
#[test]
#[ignore = "requires two local Mailpit executables in FLYENV_TEST_MAILPIT_BINS"]
fn private_inboxes_bind_both_endpoints_and_preserve_ownership_and_storage() {
    let bins: Vec<PathBuf> = env::split_paths(&env::var_os("FLYENV_TEST_MAILPIT_BINS").unwrap())
        .map(|b| b.canonicalize().unwrap())
        .collect();
    assert_eq!(bins.len(), 2);
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap().join("private mail");
    let fallback = dir.path().join("test-bin");
    fs::create_dir(&fallback).unwrap();
    let wrapper = fallback.join("mailpit");
    // This test double supplies only the selected release's genuine version probe. Its
    // controlled foreground failure is used after stopping a real inbox to exercise recovery.
    fs::create_dir(fallback.join("actual")).unwrap();
    let link = fallback.join("actual/mailpit");
    std::os::unix::fs::symlink(&bins[0], link).unwrap();
    fs::write(&wrapper,"#!/bin/sh\nif [ \"$1\" = version ]; then exec \"$(dirname \"$0\")/actual/mailpit\" \"$@\"; fi\nexit 41\n").unwrap();
    fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o700)).unwrap();
    let dirs = vec![
        bins[0].parent().unwrap(),
        bins[1].parent().unwrap(),
        fallback.as_path(),
    ];
    let app = AppContext::open(root.clone()).unwrap();
    let rows = call(&app, "mailpit.scan", json!({"dirs":dirs}));
    assert!(
        rows.as_array()
            .unwrap()
            .iter()
            .any(|r| r["bin"] == json!(wrapper.canonicalize().unwrap())),
        "{rows}"
    );
    let web = || call(&app, "mailpit.ext.webUrl", json!({}));
    assert_eq!(web(), Value::Null);
    let prefs = |bin: &Path| {
        call(
            &app,
            "mailpitPreferences.save",
            json!({"selected":bin,"dirs":dirs,"notes":{}}),
        )
    };
    prefs(&bins[0]);
    let (port, smtp) = free_ports();
    let read = || call(&app, "mailpit.configRead", json!({}));
    let save = |s: &str| {
        call(
            &app,
            "mailpit.configSave",
            json!({"revision":read()["revision"],"text":s}),
        )
    };
    let original = read();
    assert_eq!(
        original["text"],
        call(&app, "mailpit.configDefault", json!({}))
    );
    let text = original["text"]
        .as_str()
        .unwrap()
        .replace("0.0.0.0:", "127.0.0.1:")
        .replace(":8025", &format!(":{port}"))
        .replace(":1025", &format!(":{smtp}"))
        .replace("MP_WEBROOT=/", "MP_WEBROOT=/capture/");
    save(&text);
    let start = |bin: &Path| call(&app, "mailpit.start", json!({"bin":bin}));
    let messages = || {
        serde_json::from_str::<Value>(&http(port, "/capture/api/v1/messages")).unwrap()["messages"]
            .as_array()
            .unwrap()
            .clone()
    };
    let running = start(&bins[0]);
    assert_eq!(running["state"], "running");
    assert_eq!(web(), format!("http://127.0.0.1:{port}/capture/"));
    assert!(http(port, "/capture/").to_lowercase().contains("mailpit"));
    assert!(!http(port, "/capture/api/v1/info").is_empty());
    deliver(smtp, "ephemeral");
    let first = messages()[0]["ID"].clone();
    let content = http(
        port,
        &format!("/capture/api/v1/message/{}", first.as_str().unwrap()),
    );
    assert!(content.contains("Private fixture ephemeral"));
    let occupied = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let other = occupied.local_addr().unwrap().port();
    for local in [port, smtp] {
        save(&text.replace(&format!(":{local}"), &format!(":{other}")));
        let state = call(&app, "mailpit.status", json!({}));
        assert_eq!(
            app.request(
                "mailpit.restartSaved",
                &json!({"bin":bins[0],"generation":state["generation"]}).to_string()
            )
            .unwrap_err()
            .code,
            "listen"
        );
        assert_eq!(web(), format!("http://127.0.0.1:{port}/capture/"));
        assert_eq!(
            call(&app, "mailpit.status", json!({}))["pid"],
            running["pid"]
        );
        assert_eq!(messages()[0]["ID"], first);
    }
    save(&text);
    assert_eq!(
        app.request("mailpit.startVersion", &json!({"bin":bins[1]}).to_string())
            .unwrap_err()
            .code,
        "inUse"
    );
    let failure = app
        .request(
            "mailpit.start",
            &json!({"bin":wrapper.canonicalize().unwrap()}).to_string(),
        )
        .unwrap_err();
    assert!(failure.message.contains("Restored"), "{failure}");
    assert_eq!(messages()[0]["ID"], first);
    let switched = start(&bins[1]);
    prefs(&bins[1]);
    assert_ne!(switched["pid"], running["pid"]);
    assert!(messages().is_empty());
    let permanent = format!("{text}\nMP_DATABASE=data/inbox.sqlite\n");
    save(&permanent);
    call(
        &app,
        "mailpit.restartSaved",
        json!({"bin":bins[1],"generation":switched["generation"]}),
    );
    deliver(smtp, "persisted");
    let persistent = messages()[0]["ID"].clone();
    let log = call(&app, "mailpit.logs", json!({"kind":"server"}));
    assert!(log["text"].as_str().unwrap().contains(&port.to_string()));
    call(&app, "mailpit.logClear", json!({"kind":"server"}));
    call(&app, "mailpit.stop", json!({}));
    assert_eq!(web(), Value::Null);
    assert!(
        TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err()
            && TcpStream::connect((Ipv4Addr::LOCALHOST, smtp)).is_err()
    );
    let again = start(&bins[1]);
    assert_eq!(messages()[0]["ID"], persistent);
    let log = call(&app, "mailpit.logs", json!({"kind":"server"}));
    assert!(!log["text"].as_str().unwrap().contains('\0'));
    eprintln!(
        "Mailpit Web {port}/capture/, SMTP {smtp}, A pid {}, B {}, reopened {}, rollback retained first message",
        running["pid"], switched["pid"], again["pid"]
    );
    assert!(root.join("mailpit/data/inbox.sqlite").is_file());
    assert_eq!(
        fs::metadata(root.join("mailpit"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    app.shutdown().unwrap();
    assert!(
        TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err()
            && TcpStream::connect((Ipv4Addr::LOCALHOST, smtp)).is_err()
    );
}

#[test]
fn config_retains_path_and_revision_guards_with_external_options() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap().join("owned");
    let app = AppContext::open(root.clone()).unwrap();
    let conf = call(&app, "mailpit.configRead", json!({}));
    let base = conf["text"].as_str().unwrap();
    let outsider = dir.path().join("third-party-fixture");
    fs::write(&outsider, b"unrelated bytes").unwrap();
    let data = root.join("mailpit/data");
    std::os::unix::fs::symlink(&outsider, data.join("link.sqlite")).unwrap();
    fs::hard_link(&outsider, data.join("alias.sqlite")).unwrap();
    std::os::unix::fs::symlink(&outsider, data.join("later.sqlite-wal")).unwrap();
    for option in [
        "MP_UI_BIND_ADDR=bad:8025",
        "MP_SMTP_BIND_ADDR=127.0.0.1:0",
        "MP_SMTP_BIND_ADDR=127.0.0.1:8025",
        "MP_WEBROOT=//outside",
        "MP_DATABASE=../other.sqlite",
        "MP_DATABASE=data/link.sqlite",
        "MP_DATABASE=data/alias.sqlite",
        "MP_DATABASE=data/later.sqlite",
        "MP_LOG_FILE=../other.log",
        "MP_LOG_FILE=mailpit.conf",
        "MP_DATABASE=mailpit.log",
    ] {
        let candidate = format!("{base}\n{option}\n");
        assert!(
            app.request(
                "mailpit.configSave",
                &json!({"text":candidate,"revision":conf["revision"]}).to_string()
            )
            .is_err(),
            "{option}"
        );
    }
    assert_eq!(call(&app, "mailpit.configRead", json!({})), conf);
    assert_eq!(fs::read(&outsider).unwrap(), b"unrelated bytes");
    let accepted = format!(
        "{base}\nMP_DATABASE=https://example.invalid:4001/\nMP_WEBHOOK_URL=http://example.invalid/hook?a=b\nMP_ENABLE_SPAMASSASSIN=127.0.0.1:783\nMP_SMTP_RELAY_ALL=true\nMP_ALLOW_UNTRUSTED_TLS=true\nMP_EXTRA=value=2\n# MP_LABEL=inactive\nMP_LABEL=first\nMP_LABEL=local=fixture\nMP_WEBROOT=/archive/\nMP_LOG_FILE=logs/fixture.log\n"
    );
    let saved = call(
        &app,
        "mailpit.configSave",
        json!({"text":accepted,"revision":conf["revision"]}),
    );
    assert_eq!(saved["text"], accepted);
    assert!(
        app.request(
            "mailpit.configSave",
            &json!({"text":base,"revision":conf["revision"]}).to_string()
        )
        .is_err()
    );
    let missing = call(&app, "mailpit.logs", json!({"kind":"server"}));
    assert_eq!(missing["exists"], false);
    assert!(
        missing["path"]
            .as_str()
            .unwrap()
            .ends_with("/logs/fixture.log")
    );
    assert_eq!(call(&app, "mailpit.ext.webUrl", json!({})), Value::Null);
    app.shutdown().unwrap();
}

#[test]
fn offline_probe_retries_a_legacy_flag_once_and_caches_the_verified_version() {
    let fixture = tempfile::tempdir().unwrap();
    let dir = fixture.path().canonicalize().unwrap();
    let tools = dir.join("tools");
    fs::create_dir(&tools).unwrap();
    let bin = tools.join("mailpit");
    fs::write(
        &bin,
        r#"#!/bin/sh
test "$MP_DISABLE_VERSION_CHECK" = true || exit 12
test "$1" = version || exit 13
echo probed >> "$(dirname "$0")/count"
if [ "$2" = --no-release-check ]; then echo 'unknown flag: --no-release-check' >&2; exit 1; fi
echo 'mailpit v1.2.3 compiled with a fixture'
"#,
    )
    .unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    let app = AppContext::open(dir.join("app")).unwrap();
    for _ in 0..2 {
        let rows = call(&app, "mailpit.scan", json!({"dirs":[tools]}));
        assert!(
            rows.as_array()
                .unwrap()
                .iter()
                .any(|row| row["bin"] == json!(bin) && row["version"] == "1.2.3")
        );
    }
    assert_eq!(
        fs::read_to_string(tools.join("count"))
            .unwrap()
            .lines()
            .count(),
        2
    );
    app.shutdown().unwrap();
}

#[test]
#[ignore = "requires two installed Mailpit releases in FLYENV_TEST_MAILPIT_BINS"]
fn unexpected_exit_recovers_ephemeral_and_persistent_inboxes() {
    let bins: Vec<_> = env::split_paths(&env::var_os("FLYENV_TEST_MAILPIT_BINS").unwrap())
        .map(|p| p.canonicalize().unwrap())
        .collect();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let app = AppContext::open(root.clone()).unwrap();
    let dirs: Vec<_> = bins.iter().map(|p| p.parent().unwrap()).collect();
    call(&app, "mailpit.scan", json!({"dirs":dirs}));
    let (web, smtp) = free_ports();
    let base = call(&app, "mailpit.configRead", json!({}))["text"]
        .as_str()
        .unwrap()
        .replace("0.0.0.0:", "127.0.0.1:")
        .replace(":8025", &format!(":{web}"))
        .replace(":1025", &format!(":{smtp}"));
    let save = |text: &str| {
        let doc = call(&app, "mailpit.configRead", json!({}));
        call(
            &app,
            "mailpit.configSave",
            json!({"revision":doc["revision"],"text":text}),
        );
    };
    for (i, bin) in bins.iter().enumerate() {
        let text = if i == 0 {
            base.clone()
        } else {
            format!("{base}\nMP_DATABASE=data/inbox.sqlite\n")
        };
        save(&text);
        call(
            &app,
            "mailpitPreferences.save",
            json!({"dirs":dirs,"selected":bin,"notes":{}}),
        );
        let start = || call(&app, "mailpit.start", json!({"bin":bin}));
        let state = start();
        assert_eq!(&state["bin"], &json!(bin));
        let pid = state["pid"].as_u64().unwrap();
        deliver(smtp, "private crash proof");
        let messages = || {
            serde_json::from_str::<Value>(&http(web, "/api/v1/messages")).unwrap()["messages"]
                .as_array()
                .unwrap()
                .clone()
        };
        let id = messages()[0]["ID"].clone();
        let sent = std::process::Command::new("/bin/kill")
            .args(["-KILL", &pid.to_string()])
            .status()
            .unwrap();
        assert!(sent.success());
        let mut status = Value::Null;
        for _ in 0..100 {
            status = call(&app, "mailpit.status", json!({}));
            if status["state"] == "error" {
                break;
            }
            std::thread::sleep(Duration::from_millis(30));
        }
        assert_eq!(status["state"], "error", "{status}");
        assert!(status["pid"].is_null());
        assert_eq!(call(&app, "mailpit.ext.webUrl", json!({})), Value::Null);
        assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, web)).is_err());
        let external = TcpListener::bind((Ipv4Addr::LOCALHOST, smtp)).unwrap();
        assert!(
            app.request("mailpit.start", &json!({"bin":bin}).to_string())
                .is_err()
        );
        assert_eq!(call(&app, "mailpit.ext.webUrl", json!({})), Value::Null);
        drop(external);
        let next = start();
        assert_ne!(next["pid"], pid);
        if i == 0 {
            assert!(messages().is_empty())
        } else {
            assert_eq!(messages()[0]["ID"], id)
        }
        println!(
            "crash and recovery release {i}: {pid} -> {}, private HTTP {web} / SMTP {smtp}, SMTP occupation refused",
            next["pid"]
        );
        call(&app, "mailpit.stop", json!({}));
    }
}

#[test]
fn log_confirmation_survives_config_changes_and_file_rotation() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let app = AppContext::open(root.clone()).unwrap();
    let base = call(&app, "mailpit.configRead", json!({}))["text"]
        .as_str()
        .unwrap()
        .to_owned();
    let save = |text: &str| {
        let doc = call(&app, "mailpit.configRead", json!({}));
        call(
            &app,
            "mailpit.configSave",
            json!({"revision":doc["revision"],"text":text}),
        );
    };
    let log_a = root.join("mailpit/a.log");
    let external = root.join("external path");
    fs::create_dir_all(&external).unwrap();
    let log_b = external.join("capture.out");
    fs::write(&log_a, "first log").unwrap();
    fs::write(&log_b, "second log").unwrap();
    save(&format!("{base}\nMP_LOG_FILE={}\n", log_a.display()));
    let shown = call(&app, "mailpit.logs", json!({"kind":"server"}));
    assert_eq!(shown["text"], "first log");
    save(&format!(
        "{base}\nMP_DATABASE={}\nMP_LOG_FILE={}\n",
        external.join("inbox").display(),
        log_b.display()
    ));
    let clear = |id: &Value| {
        app.request(
            "mailpit.logClear",
            &json!({"kind":"server","expectedId":id}).to_string(),
        )
    };
    assert_eq!(clear(&shown["cursor"]["id"]).unwrap_err().code, "conflict");
    assert_eq!(fs::read_to_string(&log_b).unwrap(), "second log");
    let log = || call(&app, "mailpit.logs", json!({"kind":"server"}));
    let before_rotation = log();
    fs::rename(&log_b, log_b.with_extension("old")).unwrap();
    fs::write(&log_b, "replacement").unwrap();
    assert_eq!(
        clear(&before_rotation["cursor"]["id"]).unwrap_err().code,
        "conflict"
    );
    assert_eq!(fs::read_to_string(&log_b).unwrap(), "replacement");
    let current = log();
    clear(&current["cursor"]["id"]).unwrap();
    assert_eq!(fs::read_to_string(&log_b).unwrap(), "");
    assert_eq!(fs::read_to_string(&log_a).unwrap(), "first log");
    assert_eq!(
        fs::read_to_string(log_b.with_extension("old")).unwrap(),
        "second log"
    );
}

#[test]
#[ignore = "requires real Mailpit and openssl"]
fn private_tls_pop3_and_named_start() {
    let bins: Vec<_> =
        env::split_paths(&env::var_os("FLYENV_TEST_MAILPIT_BINS").unwrap()).collect();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let app = AppContext::open(root.clone()).unwrap();
    let dirs: Vec<_> = bins.iter().map(|bin| bin.parent().unwrap()).collect();
    let rows = call(&app, "mailpit.scan", json!({"dirs":dirs}));
    assert!(rows.as_array().unwrap().len() >= 2);
    call(
        &app,
        "mailpitPreferences.save",
        json!({"selected":bins[0],"dirs":dirs,"notes":{}}),
    );
    let inputs = root.join("mailpit/inputs");
    assert!(
        std::process::Command::new("/usr/bin/openssl")
            .current_dir(&inputs)
            .args([
                "req",
                "-x509",
                "-newkey",
                "rsa:2048",
                "-nodes",
                "-subj",
                "/CN=localhost",
                "-days",
                "1",
                "-keyout",
                "key.pem",
                "-out",
                "cert.pem"
            ])
            .output()
            .unwrap()
            .status
            .success()
    );
    fs::write(inputs.join("auth"), "fixture:local-only\n").unwrap();
    let (ui, smtp) = free_ports();
    let pop = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = pop.local_addr().unwrap().port();
    let text = format!(
        "MP_UI_BIND_ADDR=127.0.0.1:{ui}\nMP_SMTP_BIND_ADDR=127.0.0.1:{smtp}\nMP_POP3_BIND_ADDR=127.0.0.1:{port}\nMP_POP3_AUTH_FILE=inputs/auth\nMP_UI_TLS_CERT=inputs/cert.pem\nMP_UI_TLS_KEY=inputs/key.pem\nMP_SMTP_TLS_CERT=inputs/cert.pem\nMP_SMTP_TLS_KEY=inputs/key.pem\nMP_SMTP_REQUIRE_TLS=true\nMP_TAG=fixture=subject:fixture\nMP_MAX_AGE=2d\n"
    );
    let revision = call(&app, "mailpit.configRead", json!({}))["revision"].clone();
    call(
        &app,
        "mailpit.configSave",
        json!({"revision":revision,"text":text}),
    );
    let target = json!({"bin":bins[1]});
    assert!(
        app.request("mailpit.startVersion", &target.to_string())
            .unwrap_err()
            .to_string()
            .contains(&port.to_string())
    );
    drop(pop);
    let running = call(&app, "mailpit.startVersion", target);
    assert_eq!(running["bin"], json!(bins[1]));
    assert_eq!(
        call(&app, "mailpit.ext.webUrl", json!({})),
        format!("https://127.0.0.1:{ui}/")
    );
    let mut client = BufReader::new(TcpStream::connect(("127.0.0.1", port)).unwrap());
    client
        .get_ref()
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    for command in [
        "",
        "USER fixture\r\n",
        "PASS local-only\r\n",
        "STAT\r\n",
        "QUIT\r\n",
    ] {
        client.get_mut().write_all(command.as_bytes()).unwrap();
        let mut answer = String::new();
        client.read_line(&mut answer).unwrap();
        assert!(answer.starts_with("+OK"), "{answer}");
    }
    println!(
        "TLS Web {ui}, SMTP TLS {smtp}, POP3 auth + STAT {port}, PID {}",
        running["pid"]
    );
    call(&app, "mailpit.stop", json!({}));
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
    assert_eq!(
        call(&app, "mailpitPreferences.get", json!({}))["selected"],
        json!(bins[0])
    );
}

#[test]
#[ignore = "requires Mailpit, openssl and Python 3 on macOS"]
fn authenticated_local_web_smtp_starttls_and_pop3s() {
    let bin = env::split_paths(&env::var_os("FLYENV_TEST_MAILPIT_BINS").unwrap())
        .next()
        .unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let app = AppContext::open(root.clone()).unwrap();
    let dirs = [bin.parent().unwrap()];
    call(&app, "mailpit.scan", json!({"dirs":dirs}));
    call(
        &app,
        "mailpitPreferences.save",
        json!({"selected":bin,"dirs":dirs,"notes":{}}),
    );
    let inputs = root.join("mailpit/inputs");
    assert!(
        std::process::Command::new("/usr/bin/openssl")
            .current_dir(&inputs)
            .args([
                "req",
                "-x509",
                "-newkey",
                "rsa:2048",
                "-nodes",
                "-subj",
                "/CN=localhost",
                "-days",
                "1",
                "-keyout",
                "key.pem",
                "-out",
                "cert.pem"
            ])
            .output()
            .unwrap()
            .status
            .success()
    );
    fs::write(inputs.join("auth"), "fixture:local-only\n").unwrap();
    let sockets = [0; 3].map(|_| TcpListener::bind(("127.0.0.1", 0)).unwrap());
    let mut text = String::from("MP_SMTP_REQUIRE_STARTTLS=true\nMP_LABEL=private=fixture\n");
    let mut ports = vec![];
    for (key, sock) in ["UI", "SMTP", "POP3"].into_iter().zip(sockets.iter()) {
        let addr = sock.local_addr().unwrap();
        ports.push(addr.port().to_string());
        text += &format!(
            "MP_{key}_BIND_ADDR={addr}\nMP_{key}_AUTH_FILE=inputs/auth\nMP_{key}_TLS_CERT=inputs/cert.pem\nMP_{key}_TLS_KEY=inputs/key.pem\n"
        );
    }
    let revision = call(&app, "mailpit.configRead", json!({}))["revision"].clone();
    call(
        &app,
        "mailpit.configSave",
        json!({"revision":revision,"text":text}),
    );
    drop(sockets);
    let state = call(&app, "mailpit.start", json!({"bin":bin}));
    assert_eq!(state["state"], "running");
    let result=std::process::Command::new("/usr/bin/python3").args(["-I","-c",r#"
import sys,ssl,poplib,smtplib,base64,http.client,json
host='127.0.0.1'
web,smtp,pop=map(int,sys.argv[1:])
ctx=ssl.create_default_context(cafile="cert.pem")
def messages(auth):
    conn=http.client.HTTPSConnection('localhost',web,context=ctx,timeout=4)
    conn.request('GET','/api/v1/messages',headers=auth)
    response=conn.getresponse()
    data=response.read()
    conn.close()
    return response.status,data
assert messages({})[0]==401
with smtplib.SMTP(host,smtp,timeout=5) as client:
    client.ehlo()
    assert client.has_extn('starttls')
    assert client.mail('from@fixture.invalid')[0]>=400
with smtplib.SMTP('localhost',smtp,timeout=5) as client:
    client.starttls(context=ctx)
    client.login('fixture','local-only')
    client.sendmail('from@fixture.invalid','to@fixture.invalid','Subject: TLS capture\r\n\r\nMailpit')
status,data=messages({'Authorization':'Basic '+base64.b64encode(b'fixture:local-only').decode()})
assert status==200 and json.loads(data)['messages'][0]['Subject']=='TLS capture'
client=poplib.POP3_SSL('localhost',pop,context=ctx,timeout=4)
client.user('fixture')
client.pass_('local-only')
assert client.stat()[0]==1
client.quit()
"#]).args(&ports).current_dir(&inputs).env_clear().env("HOME",&root).env("PATH","/usr/bin:/bin").status().unwrap();
    call(&app, "mailpit.stop", json!({}));
    assert!(result.success());
    println!(
        "HTTPS 401 and authenticated message, STARTTLS and POP3S {ports:?} PID {}",
        state["pid"]
    );
}
