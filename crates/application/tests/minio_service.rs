//! Exercise only a disposable pair of MinIO installations and their private S3 stores.
#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::Write,
    net::{Ipv4Addr, Ipv6Addr, TcpListener, TcpStream},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
fn call(app: &AppContext, op: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(op, &args.to_string())
            .unwrap_or_else(|e| panic!("{op}: {e}")),
    )
    .unwrap()
}
fn save(app: &AppContext, text: &str) -> Value {
    let rev = call(app, "minio.configRead", json!({}));
    call(
        app,
        "minio.configSave",
        json!({"text":text,"revision":rev["revision"]}),
    )
}
fn free_ports() -> (u16, u16) {
    let a = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let b = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    (
        a.local_addr().unwrap().port(),
        b.local_addr().unwrap().port(),
    )
}
fn s3(
    port: u16,
    method: &str,
    path: &str,
    credentials: Option<(&str, &str)>,
    data: &[u8],
) -> (u16, Vec<u8>) {
    let mut cmd = Command::new("/usr/bin/curl");
    cmd.args([
        "--disable",
        "--config",
        "-",
        "--silent",
        "--show-error",
        "--noproxy",
        "*",
        "--max-time",
        "5",
        "--request",
        method,
        "--url",
        &format!("http://127.0.0.1:{port}{path}"),
        "--write-out",
        "\n%{http_code}",
    ]);
    if credentials.is_some() {
        cmd.args(["--aws-sigv4", "aws:amz:us-east-1:s3"]);
    }
    let mut body = tempfile::NamedTempFile::new().unwrap();
    body.write_all(data).unwrap();
    if method == "PUT" {
        cmd.args(["--data-binary", &format!("@{}", body.path().display())]);
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    if let Some((user, key)) = credentials {
        writeln!(child.stdin.as_mut().unwrap(), "user = \"{user}:{key}\"").unwrap();
    }
    drop(child.stdin.take());
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let split = out.stdout.iter().rposition(|b| *b == b'\n').unwrap();
    let status = std::str::from_utf8(&out.stdout[split + 1..])
        .unwrap()
        .parse()
        .unwrap();
    (status, out.stdout[..split].to_vec())
}
fn choose(app: &AppContext, bin: &Path, dirs: &[PathBuf]) {
    let rows = call(app, "minio.scan", json!({"dirs":dirs}));
    assert!(
        rows.as_array()
            .unwrap()
            .iter()
            .any(|r| r["bin"] == json!(bin)),
        "{rows}"
    );
    call(
        app,
        "minioPreferences.save",
        json!({"dirs":dirs,"selected":bin,"notes":{}}),
    );
}
fn closed(port: u16) {
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err())
}
#[test]
#[ignore = "requires two local releases and enough free space for MinIO's object threshold"]
fn signed_objects_survive_stops_and_isolated_release_switches() {
    let bins: Vec<PathBuf> = env::split_paths(&env::var_os("FLYENV_TEST_MINIO_BINS").unwrap())
        .map(|p| p.canonicalize().unwrap())
        .collect();
    assert_eq!(bins.len(), 2);
    let temp = env::var_os("FLYENV_TEST_MINIO_VOLUME")
        .map_or_else(tempfile::tempdir, tempfile::tempdir_in)
        .unwrap();
    let base = temp.path().canonicalize().unwrap();
    let root = base.join("application");
    let extra = base.join("failed-candidate");
    fs::create_dir(&extra).unwrap();
    let wrapper = extra.join("minio");
    fs::create_dir(extra.join("actual")).unwrap();
    std::os::unix::fs::symlink(&bins[0], extra.join("actual/minio")).unwrap();
    fs::write(&wrapper,"#!/bin/sh\nif [ \"$1\" = --version ]; then exec \"$(dirname \"$0\")/actual/minio\" --version; fi\nprintf '%s\\n' \"$MINIO_ROOT_PASSWORD\" >&2\nexit 41\n").unwrap();
    fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o700)).unwrap();
    let dirs = vec![
        bins[0].parent().unwrap().to_owned(),
        bins[1].parent().unwrap().to_owned(),
        extra,
    ];
    let (api, console) = free_ports();
    let app = AppContext::open(root.clone()).unwrap();
    choose(&app, &bins[0], &dirs);
    assert!(app.minio_console_credential(0, false).is_err());
    assert!(app.request("minio.ext.consoleCredential", "{}").is_err());
    let raw = fs::read_to_string(root.join("minio/minio.conf")).unwrap();
    let user = raw
        .lines()
        .find_map(|l| l.strip_prefix("MINIO_ROOT_USER="))
        .unwrap();
    let key = raw
        .lines()
        .find_map(|l| l.strip_prefix("MINIO_ROOT_PASSWORD="))
        .unwrap();
    let credentials = Some((user, key));
    let doc = call(&app, "minio.configRead", json!({}));
    let initial = doc["text"].as_str().unwrap();
    assert!(!initial.contains(key) && !initial.contains(user));
    let cfg = initial
        .replace(":9000", &format!(":{api}"))
        .replace(":9001", &format!(":{console}"));
    save(&app, &cfg);
    assert!(
        app.request(
            "minio.ext.setStorage",
            &json!({"bin":bins[0],"path":base}).to_string()
        )
        .is_err()
    );
    let a = call(&app, "minio.start", json!({"bin":bins[0]}));
    assert_eq!(a["state"], "running");
    let generation = a["generation"].as_u64().unwrap();
    let copy_credentials = |generation| {
        let access = app.minio_console_credential(generation, false).unwrap();
        let secret = app.minio_console_credential(generation, true).unwrap();
        assert!(access == user && secret == key);
    };
    copy_credentials(generation);
    assert!(app.minio_console_credential(generation + 1, true).is_err());
    assert_eq!(
        call(&app, "minio.ext.consoleUrl", json!({})),
        format!("http://127.0.0.1:{console}/")
    );
    assert_eq!(s3(api, "GET", "/", None, &[]).0, 403);
    assert_eq!(
        s3(api, "GET", "/", Some((user, "incorrect-fixture")), &[]).0,
        403
    );
    assert_eq!(s3(api, "PUT", "/private-bucket", credentials, &[]).0, 200);
    assert_eq!(
        s3(
            api,
            "PUT",
            "/private-bucket/object",
            credentials,
            b"release A"
        )
        .0,
        200
    );
    for (name, was) in [("MINIO_ADDRESS", api), ("MINIO_CONSOLE_ADDRESS", console)] {
        let blocked = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let p = blocked.local_addr().unwrap().port();
        save(
            &app,
            &cfg.replace(
                &format!("{name}=127.0.0.1:{was}"),
                &format!("{name}=127.0.0.1:{p}"),
            )
            .replace(
                "MINIO_ROOT_PASSWORD=<stored-credential>",
                "MINIO_ROOT_PASSWORD=saved-but-inactive-fixture",
            ),
        );
        assert_eq!(
            app.request("minio.restart", &json!({"bin":bins[0]}).to_string())
                .unwrap_err()
                .code,
            "listen"
        );
        let unchanged = call(&app, "minio.status", json!({}));
        assert_eq!(unchanged["pid"], a["pid"]);
        assert!(app.minio_console_credential(generation, true).is_err());
        copy_credentials(unchanged["generation"].as_u64().unwrap());
        assert_eq!(
            s3(api, "GET", "/private-bucket/object", credentials, &[]).1,
            b"release A"
        );
        save(
            &app,
            &cfg.replace(
                "MINIO_ROOT_PASSWORD=<stored-credential>",
                &format!("MINIO_ROOT_PASSWORD={key}"),
            ),
        );
    }
    let v6 = TcpListener::bind((Ipv6Addr::LOCALHOST, 0)).unwrap();
    let p = v6.local_addr().unwrap().port();
    save(
        &app,
        &cfg.replace(
            &format!("MINIO_ADDRESS=127.0.0.1:{api}"),
            &format!("MINIO_ADDRESS=127.0.0.1:{p}"),
        ),
    );
    assert_eq!(
        app.request("minio.restart", &json!({"bin":bins[0]}).to_string())
            .unwrap_err()
            .code,
        "listen"
    );
    drop(v6);
    save(&app, &cfg);
    assert_eq!(
        app.request("minio.startVersion", &json!({"bin":bins[1]}).to_string())
            .unwrap_err()
            .code,
        "inUse"
    );
    assert_eq!(
        app.request("minio.start", &json!({"bin":bins[1]}).to_string())
            .unwrap_err()
            .code,
        "dataVersion"
    );
    assert_eq!(call(&app, "minio.status", json!({}))["pid"], a["pid"]);
    let late = app
        .request("minio.start", &json!({"bin":wrapper}).to_string())
        .unwrap_err();
    assert!(
        late.message.contains("41") && late.message.contains("Restored"),
        "{late}"
    );
    assert!(!late.message.contains(key));
    let recovered = call(&app, "minio.status", json!({}));
    assert_ne!(recovered["pid"], a["pid"]);
    assert!(app.minio_console_credential(generation, true).is_err());
    copy_credentials(recovered["generation"].as_u64().unwrap());
    assert_eq!(
        s3(api, "GET", "/private-bucket/object", credentials, &[]).1,
        b"release A"
    );
    let tgt = call(&app, "minio.ext.storage", json!({"bin":bins[0]}));
    let log = call(&app, "minio.logs", json!({"kind":tgt["stderrKind"]}));
    assert!(!log["text"].as_str().unwrap().contains(key));
    assert!(
        log["text"]
            .as_str()
            .unwrap()
            .contains("[MinIO diagnostic omitted]")
    );
    let log_path = Path::new(log["path"].as_str().unwrap());
    fs::rename(log_path, log_path.with_extension("archive")).unwrap();
    fs::write(log_path, "current diagnostic\n").unwrap();
    let conflict = app
        .request(
            "minio.logClear",
            &json!({
                "kind":tgt["stderrKind"], "expectedId":log["cursor"]["id"]
            })
            .to_string(),
        )
        .unwrap_err();
    assert_eq!(conflict.code, "conflict");
    assert_eq!(
        fs::read_to_string(log_path).unwrap(),
        "current diagnostic\n"
    );
    let b_store = call(
        &app,
        "minio.ext.setStorage",
        json!({"bin":bins[1],"path":"release B"}),
    );
    assert!(Path::new(b_store["path"].as_str().unwrap()).is_dir());
    let b = call(&app, "minio.start", json!({"bin":bins[1]}));
    choose(&app, &bins[1], &dirs);
    assert_eq!(
        s3(api, "GET", "/private-bucket/object", credentials, &[]).0,
        404
    );
    assert_eq!(s3(api, "PUT", "/private-bucket", credentials, &[]).0, 200);
    assert_eq!(
        s3(
            api,
            "PUT",
            "/private-bucket/object",
            credentials,
            b"release B"
        )
        .0,
        200
    );
    save(&app, &cfg.replace("MINIO_BROWSER=on", "MINIO_BROWSER=off"));
    call(&app, "minio.restart", json!({"bin":bins[1]}));
    closed(console);
    assert!(call(&app, "minio.ext.consoleUrl", json!({})).is_null());
    let without_console = call(&app, "minio.status", json!({}));
    assert!(
        app.minio_console_credential(without_console["generation"].as_u64().unwrap(), true)
            .is_err()
    );
    assert_eq!(
        s3(api, "GET", "/private-bucket/object", credentials, &[]).1,
        b"release B"
    );
    app.shutdown().unwrap();
    drop(app);
    closed(api);
    closed(console);
    let app = AppContext::open(root).unwrap();
    choose(&app, &bins[1], &dirs);
    assert_eq!(
        call(&app, "minio.ext.storage", json!({"bin":bins[1]}))["path"],
        b_store["path"]
    );
    call(&app, "minio.start", json!({"bin":bins[1]}));
    assert_eq!(
        s3(api, "GET", "/private-bucket/object", credentials, &[]).1,
        b"release B"
    );
    let original = call(&app, "minio.start", json!({"bin":bins[0]}));
    assert_eq!(
        s3(api, "GET", "/private-bucket/object", credentials, &[]).1,
        b"release A"
    );
    call(&app, "minio.stop", json!({}));
    choose(&app, &bins[0], &dirs);
    // The private fixture is our own synthetic store. Only attach a copy.
    let external = base.join("external copy");
    let data = call(&app, "minio.ext.storage", json!({"bin":bins[0]}));
    assert!(
        Command::new("/bin/cp")
            .arg("-R")
            .arg(data["path"].as_str().unwrap())
            .arg(&external)
            .status()
            .unwrap()
            .success()
    );
    let attach = json!({"bin":bins[0],"path":external});
    assert!(
        app.request("minio.ext.setStorage", &attach.to_string())
            .is_err()
    );
    app.picked_service_data_directory("minio", &bins[0], &external)
        .unwrap();
    assert!(
        app.request(
            "minio.ext.setStorage",
            &json!({"bin":bins[1],"path":external}).to_string()
        )
        .is_err()
    );
    app.picked_service_data_directory("minio", &bins[0], &external)
        .unwrap();
    assert_eq!(call(&app, "minio.ext.cancelStorage", attach.clone()), true);
    assert!(
        app.request("minio.ext.setStorage", &attach.to_string())
            .is_err()
    );
    app.picked_service_data_directory("minio", &bins[0], &external)
        .unwrap();
    call(&app, "minio.ext.setStorage", attach);
    let busy = fs::File::open(&external).unwrap();
    busy.try_lock().unwrap();
    assert!(
        app.request("minio.start", &json!({"bin":bins[0]}).to_string())
            .is_err()
    );
    drop(busy);
    call(&app, "minio.start", json!({"bin":bins[0]}));
    assert_eq!(
        s3(api, "GET", "/private-bucket/object", credentials, &[]).1,
        b"release A"
    );
    call(&app, "minio.stop", json!({}));
    let format = external.join(".minio.sys/format.json");
    let original_format = fs::read(&format).unwrap();
    fs::write(&format, b"{}").unwrap();
    assert!(
        app.request("minio.start", &json!({"bin":bins[0]}).to_string())
            .is_err()
    );
    assert_eq!(fs::read(&format).unwrap(), b"{}");
    fs::write(&format, original_format).unwrap();
    fs::rename(&external, base.join("intact")).unwrap();
    fs::create_dir(&external).unwrap();
    assert!(
        app.request("minio.start", &json!({"bin":bins[0]}).to_string())
            .is_err()
    );
    assert_eq!(fs::read_dir(&external).unwrap().count(), 0);
    assert!(app.service_data_directory("minio", &bins[0]).is_err());
    let target = call(&app, "minio.ext.storage", json!({"bin":bins[0]}));
    call(&app, "minio.logs", json!({"kind":target["stderrKind"]}));
    call(
        &app,
        "minio.ext.setStorage",
        json!({"bin":bins[0],"path":"tls-test"}),
    );
    let certs = base.join("certificates");
    fs::create_dir(&certs).unwrap();
    assert!(
        Command::new("openssl")
            .current_dir(&certs)
            .args([
                "req",
                "-x509",
                "-newkey",
                "rsa:2048",
                "-nodes",
                "-days",
                "1",
                "-subj",
                "/CN=localhost",
                "-addext",
                "subjectAltName=IP:127.0.0.1",
                "-addext",
                "basicConstraints=critical,CA:FALSE",
                "-keyout",
                "private.key",
                "-out",
                "public.crt"
            ])
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .success()
    );
    save(
        &app,
        &format!(
            "{cfg}\nMINIO_CERTS_DIR={}\nMINIO_SITE_REGION=us-west-1\nMINIO_API_REQUESTS_MAX=12\n",
            certs.display()
        ),
    );
    call(&app, "minio.start", json!({"bin":bins[0]}));
    assert_eq!(
        call(&app, "minio.ext.consoleUrl", json!({})),
        format!("https://127.0.0.1:{console}/")
    );
    app.shutdown().unwrap();
    closed(api);
    closed(console);
    println!(
        "Owned S3 {api}/Console {console}, A {} -> recovery {}, B {}, A restored {}; both object sets persisted",
        a["pid"], recovered["pid"], b["pid"], original["pid"]
    );
}
