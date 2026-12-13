//! Opt-in native Unix FPM + private Nginx/TLS. No package, host or trust-store mutation.
#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};
fn api(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}
struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn select(app: &AppContext, bin: &Path, dirs: &[PathBuf]) {
    api(
        app,
        "phpPreferences.save",
        json!({"selected":bin,"dirs":dirs,"notes":{}}),
    );
}
#[test]
#[ignore = "set FLYENV_TEST_FPMS to two FPM binaries, FLYENV_TEST_NGINX and FLYENV_TEST_OPENSSL"]
fn independent_pools_serve_their_private_ini_over_http_and_tls() {
    let temp = tempfile::tempdir().unwrap();
    let work = temp.path().canonicalize().unwrap();
    let data = work.join("data");
    let app = AppContext::open(data.clone()).unwrap();
    let bins: Vec<_> = env::split_paths(&env::var_os("FLYENV_TEST_FPMS").unwrap())
        .map(|p| p.canonicalize().unwrap())
        .collect();
    assert_eq!(bins.len(), 2);
    let dirs: Vec<_> = bins
        .iter()
        .map(|bin| bin.parent().unwrap().parent().unwrap().to_owned())
        .collect();
    let scan = api(
        &app,
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":"php","dirs":dirs}]}),
    );
    let items = scan[0]["items"].as_array().unwrap();
    assert_eq!(scan[0]["state"], "ready");
    let mut endpoints = vec![];
    let mut inis = vec![];
    let mut versions = vec![];
    let mut targets = vec![];
    for bin in &bins {
        let row = items.iter().find(|r| r["bin"] == json!(bin)).unwrap();
        versions.push(row["version"].clone());
        select(&app, bin, &dirs);
        let ini = api(&app, "php.ext.documentTarget", json!({"bin":bin}));
        let fpm = api(
            &app,
            "php.ext.documentTarget",
            json!({"bin":bin,"document":"fpm"}),
        );
        let doc = api(&app, "php.configRead", json!({"target":ini["kind"]}));
        let changed =
            doc["text"].as_str().unwrap().to_string() + "\n; independent test\nprecision=13\n";
        let saved = api(
            &app,
            "php.configSave",
            json!({"revision":doc["revision"],"text":changed}),
        );
        assert_eq!(saved["text"], changed);
        let p = api(&app, "php.configRead", json!({"target":fpm["kind"]}));
        assert!(p["text"].as_str().unwrap().contains("[www]"));
        assert!(
            app.request(
                "php.configSave",
                &json!({"revision":p["revision"],"text":"[www]\nlisten = /tmp/unmanaged.sock"})
                    .to_string()
            )
            .is_err()
        );
        let invalid = p["text"]
            .as_str()
            .unwrap()
            .replace("pm.max_children = 20", "pm.max_children = 0");
        assert!(
            app.request(
                "php.configSave",
                &json!({"revision":p["revision"],"text":invalid}).to_string()
            )
            .is_err()
        );
        assert_eq!(
            fs::read_to_string(p["path"].as_str().unwrap()).unwrap(),
            p["text"]
        );
        api(&app, "php.check", json!({"bin":bin}));
        inis.push(saved["path"].clone());
        endpoints.push(fpm["socket"].as_str().unwrap().to_owned());
        targets.push((ini, fpm, saved));
    }
    assert_ne!(inis[0], inis[1]);
    assert_ne!(endpoints[0], endpoints[1]);
    let first = api(
        &app,
        "php.configRead",
        json!({"target":targets[0].0["kind"]}),
    );
    assert_eq!(first["path"], inis[0]);
    let revised = api(
        &app,
        "php.configSave",
        json!({"revision":first["revision"],"text":first["text"].as_str().unwrap().to_owned()+"; revised\n"}),
    );
    assert_ne!(revised["revision"], first["revision"]);
    assert!(
        app.request(
            "php.configSave",
            &json!({"revision":first["revision"],"text":"stale"}).to_string()
        )
        .is_err()
    );
    assert!(
        app.request("php.logs", &json!({"kind":"php:unknown:log"}).to_string())
            .is_err()
    );
    // An outside editor replaced the ini with identical bytes but a new file.
    let ini = PathBuf::from(first["path"].as_str().unwrap());
    let replacement = ini.with_extension("replacement");
    fs::copy(&ini, &replacement).unwrap();
    fs::rename(replacement, &ini).unwrap();
    assert!(
        app.request(
            "php.configSave",
            &json!({"revision":revised["revision"],"text":"stale identity"}).to_string()
        )
        .is_err()
    );
    let states = std::thread::scope(|s| {
        let first = s.spawn(|| api(&app, "php.startVersion", json!({"bin":bins[0]})));
        let second = api(&app, "php.startVersion", json!({"bin":bins[1]}));
        [first.join().unwrap(), second]
    });
    assert_ne!(states[0]["pid"], states[1]["pid"]);
    assert_eq!(api(&app, "php.status", json!({}))["pid"], states[1]["pid"]);
    let all = api(&app, "php.ext.serviceStatuses", json!({}));
    assert_eq!(
        all.as_array()
            .unwrap()
            .iter()
            .filter(|s| s["state"] == "running")
            .count(),
        2
    );
    assert!(
        api(&app, "php.logs", json!({"kind":targets[1].0["logKind"]}))["text"]
            .as_str()
            .unwrap()
            .contains("ready to handle connections")
    );
    let cert = work.join("cert.pem");
    let key = work.join("key.pem");
    let ssl = Command::new(env::var_os("FLYENV_TEST_OPENSSL").unwrap())
        .args([
            "req",
            "-x509",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-days",
            "1",
            "-subj",
            "/CN=127.0.0.1",
            "-addext",
            "subjectAltName=IP:127.0.0.1",
            "-keyout",
        ])
        .arg(&key)
        .arg("-out")
        .arg(&cert)
        .output()
        .unwrap();
    assert!(ssl.status.success());
    fs::write(work.join("test.php"),r#"<?php echo json_encode([PHP_VERSION, PHP_SAPI, php_ini_loaded_file(), ini_get("precision"), $_GET["q"]]);"#).unwrap();
    let listeners: Vec<_> = (0..4)
        .map(|_| TcpListener::bind(("127.0.0.1", 0)).unwrap())
        .collect();
    let ports: Vec<_> = listeners
        .iter()
        .map(|s| s.local_addr().unwrap().port())
        .collect();
    let mut config="daemon off; master_process off; pid nginx.pid; error_log error.log; events {} http { access_log off; ".to_owned();
    for t in ["client_body", "proxy", "fastcgi", "uwsgi", "scgi"] {
        config += &format!("{t}_temp_path {t}; ");
    }
    for (i, socket) in endpoints.iter().enumerate() {
        config += &format!(
            "server {{ listen 127.0.0.1:{}; listen 127.0.0.1:{} ssl; ssl_certificate cert.pem; ssl_certificate_key key.pem; location / {{ fastcgi_pass unix:{socket}; fastcgi_param SCRIPT_FILENAME \"{}/test.php\"; fastcgi_param REQUEST_METHOD $request_method; fastcgi_param QUERY_STRING $query_string; }} }} ",
            ports[2 * i],
            ports[2 * i + 1],
            work.display()
        );
    }
    config.push('}');
    fs::write(work.join("nginx.conf"), config).unwrap();
    drop(listeners);
    let mut ng = Command::new(env::var_os("FLYENV_TEST_NGINX").unwrap());
    ng.arg("-p")
        .arg(&work)
        .args(["-c", "nginx.conf", "-e", "error.log"])
        .current_dir(&work)
        .stderr(Stdio::null());
    let _nginx = Server(ng.spawn().unwrap());
    let request = |i: usize| {
        for (j, scheme) in ["http", "https"].into_iter().enumerate() {
            let url = format!(
                "{scheme}://127.0.0.1:{}/test.php?q=private",
                ports[i * 2 + j]
            );
            let out = Command::new("curl")
                .args([
                    "--noproxy",
                    "*",
                    "-fsS",
                    "--retry",
                    "6",
                    "--retry-connrefused",
                    "--retry-delay",
                    "1",
                    "--max-time",
                    "3",
                    "--cacert",
                ])
                .arg(&cert)
                .arg(url)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            let result: Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(
                result,
                json!([versions[i], "fpm-fcgi", inis[i], "13", "private"])
            );
        }
    };
    request(0);
    request(1);
    let restarted = api(
        &app,
        "php.restartSaved",
        json!({"bin":bins[0],"generation":states[0]["generation"]}),
    );
    assert_ne!(restarted["pid"], states[0]["pid"]);
    assert_eq!(api(&app, "php.status", json!({}))["pid"], states[1]["pid"]);
    api(&app, "php.stopVersion", json!({"bin":bins[0]}));
    assert!(!Path::new(&endpoints[0]).exists());
    request(1);
    let (ini, _, _) = &targets[0];
    fs::write(&endpoints[0], b"unrelated").unwrap();
    assert!(
        app.request("php.startVersion", &json!({"bin":bins[0]}).to_string())
            .is_err()
    );
    assert_eq!(fs::read(&endpoints[0]).unwrap(), b"unrelated");
    select(&app, &bins[0], &dirs);
    api(&app, "php.configRead", json!({"target":ini["kind"]}));
    app.shutdown().unwrap();
    let end = Instant::now() + Duration::from_secs(3);
    while Path::new(&endpoints[1]).exists() {
        assert!(Instant::now() < end);
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(fs::read(&endpoints[0]).unwrap(), b"unrelated");
}

fn candidate(dir: &Path, name: &str, sapi: &str) -> std::io::Result<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    let prefix = dir.join(name);
    fs::create_dir_all(prefix.join("sbin"))?;
    let bin = prefix.join("sbin/php-fpm");
    fs::write(
        &bin,
        format!("#!/bin/sh\n[ \"$1 $2\" = '-n -v' ] && echo 'PHP 8.4.23 ({sapi})'\n"),
    )?;
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700))?;
    Ok(bin)
}

#[test]
fn only_verified_fpm_can_supply_a_row_document_and_preferences() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let dir = root.join("installations");
    let a = candidate(&dir, "A", "fpm-fcgi").unwrap();
    let b = candidate(&dir, "same-version B", "fpm-fcgi").unwrap();
    let cli = candidate(&dir, "cli-only", "cli").unwrap();
    let data = root.join("data");
    let app = AppContext::open(data.clone()).unwrap();
    let rows = api(&app, "php.scan", json!({"dirs":[dir]}));
    assert!(
        rows.as_array()
            .unwrap()
            .iter()
            .all(|r| r["bin"] != json!(cli))
    );
    assert!(
        app.request(
            "phpPreferences.save",
            &json!({"selected":cli,"dirs":[dir],"notes":{}}).to_string()
        )
        .is_err()
    );
    let target = |bin: &Path| api(&app, "php.ext.documentTarget", json!({"bin":bin}));
    let ta = target(&a);
    let tb = target(&b);
    assert_ne!(ta["kind"], tb["kind"]);
    assert_ne!(ta["socket"], tb["socket"]);
    assert_eq!(ta["series"], "8.4");
    assert!(app.request("php.configRead", "{}").is_err());
    let doc = api(&app, "php.configRead", json!({"target":tb["kind"]}));
    let original = fs::read(doc["path"].as_str().unwrap()).unwrap();
    select(&app, &a, std::slice::from_ref(&dir));
    let theirs = api(&app, "php.configRead", json!({"target":tb["kind"]}));
    assert_eq!(theirs["path"], doc["path"]);
    assert_eq!(
        api(&app, "phpPreferences.get", json!({}))["selected"],
        json!(a)
    );
    fs::rename(&b, b.with_extension("retired")).unwrap();
    assert!(
        app.request(
            "php.configSave",
            &json!({"revision":doc["revision"],"text":"stale"}).to_string()
        )
        .is_err()
    );
    assert_eq!(fs::read(doc["path"].as_str().unwrap()).unwrap(), original);
    assert_eq!(api(&app, "php.ext.serviceStatuses", json!({})), json!([]));
}

#[test]
fn row_logs_distinguish_missing_empty_and_rotated_files_and_recheck_before_clear() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let dir = root.join("installations");
    let a = candidate(&dir, "A", "fpm-fcgi").unwrap();
    let b = candidate(&dir, "same-version B", "fpm-fcgi").unwrap();
    let app = AppContext::open(root.join("data")).unwrap();
    api(&app, "php.scan", json!({"dirs":[dir]}));
    select(&app, &a, &[dir]);
    let target = api(&app, "php.ext.documentTarget", json!({"bin":b}));
    let doc = api(&app, "php.configRead", json!({"target":target["kind"]}));
    let ini = Path::new(doc["path"].as_str().unwrap());
    let logs = ini.parent().unwrap().join("var/log");
    let error = target["errorLogKind"].as_str().unwrap();
    let read = |kind: &str| api(&app, "php.logs", json!({"kind":kind}));
    let reject_clear = |args: Value| {
        app.request("php.logClear", &args.to_string())
            .unwrap_err()
            .code
    };

    // An explicit empty PHP entry wins over a global value. Never substitute
    // the FPM log for an unconfigured PHP error log.
    fs::write(logs.join("php-fpm.log"), "master").unwrap();
    fs::write(ini, "error_log = log/php-fpm.log\n[PHP]\nerror_log =\n").unwrap();
    let empty = read(error);
    assert_eq!(empty["path"], "");
    assert_eq!(empty["exists"], false);
    assert_eq!(
        reject_clear(json!({"kind":error,"expectedId":"stale"})),
        "missing"
    );
    assert!(app.log_file_for_reveal("php", error).is_err());
    fs::write(ini, "error_log = log/global.log\n").unwrap();
    assert_eq!(read(error)["path"], json!(logs.join("global.log")));
    let path = logs.join("PHP ; errors.log");
    fs::write(
        ini,
        format!(
            "error_log = log/global.log\n[PHP]\nerror_log = \"{}\" ; local\n",
            path.display()
        ),
    )
    .unwrap();
    let missing = read(error);
    assert_eq!(missing["exists"], false);
    assert_eq!(missing["path"], json!(path));
    assert!(missing["cursor"].is_null());
    assert!(app.log_file_for_reveal("php", error).is_err());
    assert!(!path.exists());
    fs::write(&path, "").unwrap();
    let blank = read(error);
    assert_eq!(blank["exists"], true);
    assert_eq!(blank["text"], "");
    assert!(blank["cursor"]["id"].is_string());
    assert_eq!(app.log_file_for_reveal("php", error).unwrap(), path);

    fs::write(&path, "first").unwrap();
    let first = api(
        &app,
        "php.logs",
        json!({"kind":error,"cursor":blank["cursor"]}),
    );
    assert_eq!(first["text"], "first");
    assert_eq!(first["reset"], false);
    let old = logs.join("previous.log");
    fs::rename(&path, &old).unwrap();
    fs::write(&path, "second").unwrap();
    let next = api(
        &app,
        "php.logs",
        json!({"kind":error,"cursor":first["cursor"]}),
    );
    assert_eq!(next["reset"], true);
    assert_eq!(next["text"], "second");
    assert_ne!(next["cursor"]["id"], first["cursor"]["id"]);
    assert_eq!(reject_clear(json!({"kind":error})), "conflict");
    assert_eq!(
        reject_clear(json!({"kind":error,"expectedId":first["cursor"]["id"]})),
        "conflict"
    );
    assert_eq!(fs::read(&path).unwrap(), b"second");
    api(
        &app,
        "php.logClear",
        json!({"kind":error,"expectedId":next["cursor"]["id"]}),
    );
    assert_eq!(fs::read(&path).unwrap(), b"");
    assert_eq!(fs::read(&old).unwrap(), b"first");

    let slow = target["slowLogKind"].as_str().unwrap();
    let slow_file = logs.join("php-fpm-slow.log");
    fs::write(&slow_file, "slow").unwrap();
    let chunk = read(slow);
    assert_eq!(chunk["text"], "slow");
    assert_eq!(app.log_file_for_reveal("php", slow).unwrap(), slow_file);
    assert_eq!(reject_clear(json!({"kind":slow})), "conflict");
    api(
        &app,
        "php.logClear",
        json!({"kind":slow,"expectedId":chunk["cursor"]["id"]}),
    );
    assert_eq!(fs::read(&slow_file).unwrap(), b"");
    let fpm = target["logKind"].as_str().unwrap();
    assert_eq!(read(fpm)["text"], "master");
    // The legacy FPM-only clear operation remains available.
    api(&app, "php.logClear", json!({"kind":fpm}));
    assert_eq!(fs::read(logs.join("php-fpm.log")).unwrap(), b"");
}

#[test]
fn error_log_cannot_grant_access_to_other_installations_or_external_files() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let dir = root.join("installations");
    let a = candidate(&dir, "A", "fpm-fcgi").unwrap();
    let b = candidate(&dir, "B", "fpm-fcgi").unwrap();
    let app = AppContext::open(root.join("data")).unwrap();
    api(&app, "php.scan", json!({"dirs":[dir]}));
    let paths = |bin: &Path| {
        let target = api(&app, "php.ext.documentTarget", json!({"bin":bin}));
        let doc = api(&app, "php.configRead", json!({"target":target["kind"]}));
        (
            PathBuf::from(doc["path"].as_str().unwrap()),
            target["errorLogKind"].clone(),
        )
    };
    let (ini, kind) = paths(&a);
    let (other, _) = paths(&b);
    let logs = ini.parent().unwrap().join("var/log");
    let private = logs.join("mine.log");
    fs::write(&private, "private").unwrap();
    fs::write(&ini, "error_log = log/mine.log\n").unwrap();
    let chunk = api(&app, "php.logs", json!({"kind":kind}));
    assert_eq!(chunk["text"], "private");
    let clear = json!({"kind":kind,"expectedId":chunk["cursor"]["id"]});
    for victim in [
        root.join("outside.log"),
        other.parent().unwrap().join("var/log/b.log"),
        logs.join("not-a-log.txt"),
    ] {
        fs::write(&victim, "untouched").unwrap();
        fs::write(
            &ini,
            format!("[PHP]\nerror_log = \"{}\"\n", victim.display()),
        )
        .unwrap();
        assert_eq!(
            app.request("php.logs", &json!({"kind":kind}).to_string())
                .unwrap_err()
                .code,
            "outsideRoot"
        );
        assert_eq!(
            app.request("php.logClear", &clear.to_string())
                .unwrap_err()
                .code,
            "outsideRoot"
        );
        assert!(
            app.log_file_for_reveal("php", kind.as_str().unwrap())
                .is_err()
        );
        assert_eq!(fs::read(&victim).unwrap(), b"untouched");
    }
    let link = logs.join("linked.log");
    std::os::unix::fs::symlink(root.join("outside.log"), &link).unwrap();
    fs::write(&ini, "error_log = log/linked.log\n").unwrap();
    assert!(
        app.request("php.logs", &json!({"kind":kind}).to_string())
            .is_err()
    );
    assert!(app.request("php.logClear", &clear.to_string()).is_err());
    assert!(
        app.log_file_for_reveal("php", kind.as_str().unwrap())
            .is_err()
    );
    assert_eq!(fs::read(root.join("outside.log")).unwrap(), b"untouched");
    assert_eq!(fs::read(&private).unwrap(), b"private");
}
