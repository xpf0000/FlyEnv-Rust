//! Exercise the public routes with a throwaway desktop HOME, including the
//! legacy app, server and cache trees. None of the tests open the user's data.
#![cfg(any(unix, windows))]
use flyenv_application::AppContext;
use flyenv_core::download::github_release::CACHE;
use serde_json::{Value, json};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

#[cfg(unix)]
use std::{
    net::{Ipv4Addr, TcpListener, TcpStream},
    os::unix::fs::PermissionsExt,
};

#[cfg(windows)]
const RELEASES: [(&str, &str, &str, &str); 5] = [
    ("consul", "2.1.1", "consul.exe", "zip"),
    ("etcd", "3.7.5", "etcd.exe", "zip"),
    ("rnacos", "0.8.10", "rnacos.exe", "zip"),
    ("temporal", "1.33.0", "temporal-server.exe", "zip"),
    ("temporal-cli", "1.11.0", "temporal.exe", "zip"),
];
#[cfg(unix)]
const RELEASES: [(&str, &str, &str, &str); 5] = [
    ("consul", "2.1.1", "consul", "zip"),
    ("etcd", "3.7.5", "etcd", "zip"),
    ("rnacos", "0.8.10", "rnacos", "tgz"),
    ("temporal", "1.33.0", "temporal-server", "tar.gz"),
    ("temporal-cli", "1.11.0", "temporal", "tar.gz"),
];

fn desktop(test: &str, body: impl FnOnce(&Path, &Path)) {
    let var = "FLYENV_GOVERNANCE_TEST_CHILD";
    if env::var(var).as_deref() != Ok(test) {
        let temp = tempfile::Builder::new()
            .prefix("flyenv-governance-")
            .tempdir()
            .unwrap();
        let home = temp.path().canonicalize().unwrap();
        let mut child = Command::new(env::current_exe().unwrap());
        child
            .args(["--exact", test, "--include-ignored", "--nocapture"])
            .current_dir(&home)
            .env("HOME", &home)
            .env("ZDOTDIR", &home)
            .env("CFFIXED_USER_HOME", &home)
            .env(var, test)
            .env_remove("FLYENV_DATA_ROOT")
            .env_remove("FLYENV_POC_HOME")
            .env_remove("FLYENV_LEGACY_ROOT")
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("PORTABLE_EXECUTABLE_DIR");
        #[cfg(windows)]
        child
            .env("APPDATA", &home)
            .env("LOCALAPPDATA", &home)
            .env("USERPROFILE", &home)
            .env("TMP", &home)
            .env("TEMP", &home)
            .env("FLYENV_DATA_ROOT", home.join("FlyEnv Data"));
        let exit = child.status().unwrap();
        assert!(
            exit.success() && home.join("passed").is_file(),
            "{test} failed"
        );
        return;
    }
    let home = env::current_dir().unwrap().canonicalize().unwrap();
    assert_eq!(env::var_os("HOME").unwrap(), home.as_os_str());
    assert!(
        home.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("flyenv-governance-")
    );
    #[cfg(windows)]
    let profile = flyenv_platform::paths::data_dir().unwrap();
    #[cfg(unix)]
    let profile = flyenv_platform::paths::desktop_profile()
        .unwrap()
        .to_owned();
    #[cfg(target_os = "macos")]
    let legacy = home.join("Library/PhpWebStudy");
    #[cfg(windows)]
    let legacy = home.join("FlyEnv Data");
    #[cfg(all(unix, not(target_os = "macos")))]
    let legacy = home.join(".config/FlyEnv");
    assert!(profile.starts_with(&home) && legacy.starts_with(&home));
    fs::create_dir_all(legacy.join("server/cache")).unwrap();
    body(&profile, &legacy);
    fs::write(home.join("passed"), "").unwrap();
}

fn api(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}

fn select(app: &AppContext, module: &str, version: &str, bin: &Path) {
    let scan = api(app, &format!("{module}.scan"), json!({"dirs":[]}));
    assert!(
        scan.as_array()
            .unwrap()
            .iter()
            .any(|row| row["bin"] == json!(bin) && row["version"] == version),
        "{module}: {scan}"
    );
    api(
        app,
        &format!("{module}Preferences.save"),
        json!({"selected":bin,"dirs":[],"notes":{}}),
    );
}

fn documents(app: &AppContext, legacy: &Path, module: &str, version: &str, bin: &Path) {
    let call = |name: &str, args| api(app, &format!("{module}.{name}"), args);
    let root = legacy.join("server").join(module);
    let (doc, default, kind) = match module {
        "consul" => (
            "consul-2.json".into(),
            Some("consul-2.default".into()),
            "consul".into(),
        ),
        "etcd" => (
            "etcd.yaml".into(),
            Some("etcd.yaml.default".into()),
            format!("out:{version}:{}", bin.display()),
        ),
        "rnacos" => ("rnacos.env".into(), None, "out".into()),
        "temporal" => (
            format!("config/temporal-v{version}.yaml"),
            Some(format!("config/temporal-v{version}.yaml.default")),
            "server-out".into(),
        ),
        "temporal-cli" => (
            format!("temporal-cli-v{version}.conf"),
            Some(format!("temporal-cli-v{version}.conf.default")),
            "start-out".into(),
        ),
        _ => unreachable!(),
    };
    let path = root.join(doc);
    assert!(!path.exists());
    let file = call("configRead", json!({}));
    assert_eq!(file["path"], json!(path), "{module}");
    // Use the target from each page's file toolbar. The single-file CLI
    // and etcd pages have no sub-selector, while Consul binds the major.
    let target = match module {
        "consul" => Some(version.split('.').next().unwrap()),
        "rnacos" => Some("en"),
        "temporal" => Some("server"),
        _ => None,
    };
    let revealed = match target {
        Some(key) => app.config_file_for_reveal_target(module, Some(key)),
        None => app.config_file_for_reveal(module),
    };
    assert_eq!(revealed.unwrap(), path, "{module}");
    if module == "temporal-cli" {
        assert_eq!(
            app.config_file_for_reveal_target(module, Some("config"))
                .unwrap(),
            path
        );
    }
    if module != "etcd" {
        assert!(
            app.config_file_for_reveal_target(module, Some("unexpected"))
                .is_err()
        );
    }
    let original = fs::read_to_string(&path).unwrap();
    assert_eq!(file["text"], original);
    if module == "consul" {
        let body: Value = serde_json::from_str(&original).unwrap();
        if cfg!(windows) {
            assert_eq!(body["raft_logstore"], json!({"backend":"boltdb"}));
        } else {
            assert!(body.get("raft_logstore").is_none());
        }
    }
    #[cfg(windows)]
    if matches!(module, "temporal" | "temporal-cli") {
        let dir = flyenv_platform::discovery::windows::external_path(root.to_str().unwrap())
            .replace('\\', "/");
        for file in if module == "temporal" {
            &["default.db", "visibility.db"][..]
        } else {
            &["dev.db"][..]
        } {
            assert!(
                original.contains(&format!("{dir}/data/{file}")),
                "{original}"
            );
        }
    }
    let reset = call("configDefault", json!({}));
    if let Some(base) = default {
        assert_eq!(fs::read_to_string(root.join(base)).unwrap(), original);
        assert_eq!(reset, original);
    } else {
        assert!(reset.as_str().unwrap().contains("RNACOS_DATA_DIR"));
        assert!(original.contains(root.join("data").to_str().unwrap()));
    }
    let text = if module == "consul" {
        format!("{original}\n ")
    } else {
        format!("{original}\n# key=a=b\n")
    };
    let args = json!({"text":text,"revision":file["revision"]});
    call("configSave", args.clone());
    assert!(
        app.request(&format!("{module}.configSave"), &args.to_string())
            .is_err()
    );
    assert_eq!(fs::read_to_string(path).unwrap(), text);
    let log = if module == "consul" {
        root.join("consul.log")
    } else {
        root.join(format!("{module}-{version}-start-out.log"))
    };
    assert_eq!(call("logs", json!({"kind":kind}))["exists"], false);
    fs::write(&log, "ready\n").unwrap();
    let chunk = call("logs", json!({"kind":kind}));
    assert_eq!(
        app.log_file_for_reveal(module, &kind).unwrap(),
        log,
        "{module}"
    );
    assert_eq!(chunk["text"], "ready\n");
    fs::rename(&log, log.with_extension("previous")).unwrap();
    fs::write(&log, "rotated\n").unwrap();
    assert!(
        app.request(
            &format!("{module}.logClear"),
            &json!({"kind":kind,"expectedId":chunk["cursor"]["id"]}).to_string()
        )
        .is_err()
    );
    assert_eq!(fs::read_to_string(&log).unwrap(), "rotated\n");
    let new = call("logs", json!({"kind":kind,"cursor":chunk["cursor"]}));
    assert_eq!(new["text"], "rotated\n");
    call(
        "logClear",
        json!({"kind":kind,"expectedId":new["cursor"]["id"]}),
    );
    assert_eq!(fs::metadata(&log).unwrap().len(), 0);
    eprintln!("{module}: desktop config and reset, stale revision, log rotation and clear passed");
}

#[cfg(unix)]
#[test]
fn legacy_app_selection_and_documents() {
    desktop("legacy_app_selection_and_documents", |profile, legacy| {
        let app = AppContext::open(profile.into()).unwrap();
        for (module, version, exe, _) in RELEASES {
            let bin = legacy.join("app").join(module).join(version).join(exe);
            fs::create_dir_all(bin.parent().unwrap()).unwrap();
            let banner = match module {
                "consul" => format!("Consul v{version}"),
                "etcd" => format!("etcd Version: {version}"),
                "rnacos" => format!("rnacos v{version}"),
                _ => format!("temporal version {version}"),
            };
            let probe = if module == "consul" {
                "version"
            } else {
                "--version"
            };
            fs::write(
                &bin,
                format!("#!/bin/sh\ntest \"$*\" = {probe} || exit 9\necho '{banner}'\n"),
            )
            .unwrap();
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
            select(&app, module, version, &bin);
            documents(&app, legacy, module, version, &bin);
        }
        app.shutdown().unwrap();
        drop(app);
        let app = AppContext::open(profile.into()).unwrap();
        for (module, version, exe, _) in RELEASES {
            let bin = legacy.join("app").join(module).join(version).join(exe);
            assert_eq!(
                api(&app, &format!("{module}Preferences.get"), json!({}))["selected"],
                json!(bin)
            );
            api(&app, &format!("{module}.scan"), json!({"dirs":[]}));
            let file = api(&app, &format!("{module}.configRead"), json!({}));
            let path = Path::new(file["path"].as_str().unwrap());
            assert!(path.starts_with(legacy.join("server").join(module)));
            assert_eq!(file["text"], fs::read_to_string(path).unwrap());
        }
        app.shutdown().unwrap();
    });
}

#[test]
#[ignore = "Requires official platform release archives in FLYENV_GOVERNANCE_DIST"]
fn official_archives_in_desktop_cache() {
    desktop("official_archives_in_desktop_cache", |profile, legacy| {
        let app = AppContext::open(profile.into()).unwrap();
        let dist = PathBuf::from(env::var_os("FLYENV_GOVERNANCE_DIST").unwrap());
        for (module, version, exe, ext) in RELEASES {
            let call = |name: &str, args| api(&app, &format!("{module}.{name}"), args);
            call("status", json!({}));
            let versions = profile.join(module).join("cache");
            fs::create_dir_all(&versions).unwrap();
            fs::write(versions.join(CACHE), json!([version]).to_string()).unwrap();
            let archive = format!("{module}-{version}.{ext}");
            fs::copy(
                dist.join(&archive),
                legacy.join("server/cache").join(&archive),
            )
            .unwrap();
            assert_eq!(call("catalog", json!({}))[0]["installed"], false);
            // The static page has no cancel button. Exercise the actual
            // version-scoped bridge and check legacy polling before retrying.
            let dir = legacy.join("app").join(module).join(version);
            let cached = legacy.join("server/cache").join(&archive);
            let length = cached.metadata().unwrap().len();
            call("download", json!({"version":version}));
            call("ext.cancelTransfer", json!({"version":version}));
            let end = Instant::now() + Duration::from_secs(30);
            loop {
                let status = call("downloadStatus", json!({}));
                assert_eq!(status["version"], version);
                if status["state"] == "cancelled" {
                    assert_eq!(call("ext.transfers", json!({}))[0], status);
                    break;
                }
                assert!(
                    Instant::now() < end
                        && matches!(
                            status["state"].as_str(),
                            Some("downloading" | "verifying" | "installing")
                        ),
                    "{module} {status}"
                );
                thread::sleep(Duration::from_millis(10));
            }
            assert!(!dir.exists());
            assert_eq!(cached.metadata().unwrap().len(), length);
            assert!(!fs::read_dir(dir.parent().unwrap()).unwrap().any(|entry| {
                entry
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".transfer-")
            }));
            assert_eq!(call("ext.localReleases", json!({}))[0]["installed"], false);
            eprintln!("{archive}: row cancelled, no publication or staging, cached bytes retained");
            call("download", json!({"version":version}));
            let until = Instant::now() + Duration::from_secs(240);
            loop {
                let status = call("downloadStatus", json!({}));
                assert_eq!(status["version"], version);
                if status["state"] == "installed" {
                    break;
                }
                assert!(
                    Instant::now() < until
                        && matches!(
                            status["state"].as_str(),
                            Some("downloading" | "verifying" | "installing")
                        ),
                    "{module} {status}"
                );
                thread::sleep(Duration::from_millis(50));
            }
            let bin = dir.join(exe);
            assert!(bin.is_file());
            let listed = call("catalog", json!({}));
            assert_eq!(listed[0]["installed"], true);
            assert_eq!(listed[0]["managed"], true);
            assert_eq!(call("ext.localReleases", json!({}))[0]["installed"], true);
            select(&app, module, version, &bin);
            #[cfg(windows)]
            documents(&app, legacy, module, version, &bin);
            // This optional live step is for a disposable, offline guest only.
            #[cfg(any(target_os = "linux", windows))]
            if env::var("FLYENV_GOVERNANCE_GUEST").as_deref() == Ok("1") {
                let primary = legacy
                    .join("server")
                    .join(module)
                    .join(format!("{module}.pid"));
                let pid = legacy.join("server/pid").join(format!("{module}.pid"));
                for path in [&primary, &pid] {
                    fs::create_dir_all(path.parent().unwrap()).unwrap();
                    assert!(!path.exists());
                    fs::write(path, " \n").unwrap();
                }
                let start = call("start", json!({"bin":bin}));
                assert_eq!(start["state"], "running", "{module}: {start}");
                assert_eq!(call("status", json!({}))["pid"], start["pid"]);
                for path in [&primary, &pid] {
                    assert_eq!(
                        fs::read_to_string(path).unwrap().trim(),
                        start["pid"].to_string()
                    );
                }
                assert_eq!(call("stop", json!({}))["state"], "stopped");
                assert!(!pid.exists() && !primary.exists());
                #[cfg(target_os = "linux")]
                if matches!(module, "temporal" | "temporal-cli") {
                    reopen_relative(call, legacy, module, version, &bin);
                    assert!(!pid.exists());
                }
                eprintln!(
                    "{module}: actual service {} started, both status and PID checked, stopped",
                    start["pid"]
                );
            }
            #[cfg(windows)]
            {
                let local = call("removalIdentity", json!({"version":version}));
                assert_eq!(local, listed[0]["removalIdentity"]);
            }
            let remove = |identity: &Value| {
                app.request(&format!("{module}.uninstall"), &json!({"confirmed":true,"confirmation":"Force Delete","version":version,"removalIdentity":identity}).to_string())
            };
            assert!(remove(&json!("invalid")).is_err());
            assert!(bin.is_file());
            let id = &listed[0]["removalIdentity"];
            if module == "etcd" {
                let member = dir.join("default.etcd");
                fs::create_dir(&member).unwrap();
                assert!(remove(id).is_err());
                assert!(member.is_dir());
                fs::remove_dir(&member).unwrap();
            }
            remove(id).unwrap();
            assert!(!dir.exists());
            assert_eq!(call("catalog", json!({}))[0]["installed"], false);
            eprintln!(
                "{archive}: cached install, official binary probe and identity-bound removal passed"
            );
        }
        app.shutdown().unwrap();
    });
}

#[cfg(target_os = "linux")]
fn reopen_relative(
    call: impl Fn(&str, Value) -> Value,
    legacy: &Path,
    module: &str,
    version: &str,
    bin: &Path,
) {
    use std::os::unix::fs::MetadataExt;
    let root = legacy.join("server").join(module);
    let (config, names) = if module == "temporal" {
        (
            root.join(format!("config/temporal-v{version}.yaml")),
            &["default.db", "visibility.db"][..],
        )
    } else {
        (
            root.join(format!("temporal-cli-v{version}.conf")),
            &["dev.db"][..],
        )
    };
    let mut text = fs::read_to_string(&config).unwrap();
    let mut files = Vec::new();
    for name in names {
        let path = root.join("data").join(name);
        let absolute = path.to_str().unwrap();
        assert!(text.contains(absolute));
        text = text.replace(absolute, &format!("data/{name}"));
        let identity = path.metadata().unwrap().ino();
        files.push((path, identity));
    }
    fs::write(&config, text).unwrap();
    let current = call("start", json!({"bin":bin}));
    assert_eq!(current["state"], "running");
    let pid = current["pid"].as_u64().unwrap();
    assert_eq!(fs::read_link(format!("/proc/{pid}/cwd")).unwrap(), root);
    let open = fs::read_dir(format!("/proc/{pid}/fd"))
        .unwrap()
        .filter_map(|entry| fs::read_link(entry.ok()?.path()).ok())
        .collect::<Vec<_>>();
    for (file, identity) in files {
        assert!(open.contains(&file), "missing {file:?} in {open:?}");
        assert_eq!(file.metadata().unwrap().ino(), identity);
    }
    assert!(!bin.parent().unwrap().join("data").exists());
    assert_eq!(call("stop", json!({}))["state"], "stopped");
    eprintln!("{module}: PID {pid} reopened {names:?} with relative paths and unchanged inodes");
}

#[cfg(unix)]
fn install_file(dist: &Path, legacy: &Path, name: &str) -> PathBuf {
    let bin = legacy.join("app").join(name);
    fs::create_dir_all(bin.parent().unwrap()).unwrap();
    fs::copy(dist.join(name), &bin).unwrap();
    bin
}

#[cfg(unix)]
fn listener(port: u16) -> String {
    let output = Command::new(if cfg!(target_os = "macos") {
        "/usr/sbin/lsof"
    } else {
        "/usr/bin/lsof"
    })
    .args(["-nP", "-t", &format!("-iTCP:{port}"), "-sTCP:LISTEN"])
    .output()
    .unwrap();
    let pid = String::from_utf8(output.stdout).unwrap().trim().to_owned();
    assert!(pid.parse::<u32>().unwrap() > 1);
    pid
}

#[cfg(unix)]
fn panel_signal(pid: &str, bin: &Path, signal: &str) {
    assert!(pid.parse::<u32>().unwrap() > 1);
    #[cfg(target_os = "macos")]
    {
        let output = Command::new("/bin/ps")
            .args(["-wwx", "-p", pid, "-o", "ppid=,pgid=,command="])
            .output()
            .unwrap();
        let identity = String::from_utf8(output.stdout).unwrap();
        assert!(
            output.status.success() && !identity.trim().is_empty(),
            "{signal} {pid}: {} {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
        let mut fields = identity.split_whitespace();
        assert_eq!(fields.next().unwrap(), std::process::id().to_string());
        assert_eq!(fields.next().unwrap(), pid);
        assert!(identity.contains(&format!(" {} -r ", bin.canonicalize().unwrap().display())));
    }
    #[cfg(target_os = "linux")]
    assert_eq!(
        fs::read_link(format!("/proc/{pid}/exe")).unwrap(),
        bin.canonicalize().unwrap()
    );
    let status = Command::new("/bin/sh")
        .args(["-c", r#"kill "-$1" "$2""#, "panel-test", signal, pid])
        .status()
        .unwrap();
    assert!(status.success());
}

#[cfg(unix)]
fn temporal_panel(test: &str, download: bool) {
    desktop(test, |profile, legacy| {
        let dist = PathBuf::from(env::var_os("FLYENV_GOVERNANCE_RELEASES").unwrap());
        let (version, cli_version) = if cfg!(target_os = "linux") {
            (RELEASES[3].1, RELEASES[4].1)
        } else {
            ("1.31.2", "1.8.1")
        };
        let cli = install_file(
            &dist,
            legacy,
            &format!("temporal-cli/{cli_version}/temporal"),
        );
        let bin = install_file(
            &dist,
            legacy,
            &format!("temporal/{version}/temporal-server"),
        );
        if !download {
            install_file(&dist, legacy, "temporal-ui/ui-server");
        }
        let app = AppContext::open(profile.into()).unwrap();
        select(&app, "temporal", version, &bin);
        let call = |route: &str, args| api(&app, &format!("temporal.{route}"), args);
        let base = legacy.join("server/temporal");
        let sockets: Vec<_> = (0..10)
            .map(|_| TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap())
            .collect();
        let ports: Vec<_> = sockets
            .iter()
            .map(|s| s.local_addr().unwrap().port())
            .collect();
        for target in ["server", "ui"] {
            let doc = call("configRead", json!({"target":target}));
            let mut updated = doc["text"].as_str().unwrap().replace(
                "  worker:\n    rpc:\n",
                "  worker:\n    rpc:\n      bindOnLocalHost: true\n",
            );
            for (idx, default) in [
                "7233", "7243", "7234", "7235", "6933", "6934", "6935", "6939", "7936", "8233",
            ]
            .iter()
            .enumerate()
            {
                updated = updated
                    .replace(&format!(": {default}"), &format!(": {{port{idx}}}"))
                    .replace(&format!(":{default}"), &format!(":{{port{idx}}}"));
            }
            for (idx, port) in ports.iter().enumerate() {
                updated = updated.replace(&format!("{{port{idx}}}"), &port.to_string());
            }
            call(
                "configSave",
                json!({"text":updated,"revision":doc["revision"]}),
            );
        }
        assert!(app.request("temporal.ext.openPanel", "{}").is_err());
        assert!(!base.join("temporal-ui-start-out.log").exists());
        let blocker = sockets.into_iter().next_back().unwrap();
        let start = call("start", json!({"bin":bin}));
        assert_eq!(start["state"], "running");
        let primary = base.join("temporal.pid");
        let registry = legacy.join("server/pid/temporal.pid");
        let panel = base.join("temporal-ui.pid");
        for path in [&primary, &registry] {
            assert_eq!(
                fs::read_to_string(path).unwrap().trim(),
                start["pid"].to_string()
            );
        }
        let error = app.request("temporal.ext.openPanel", "{}").unwrap_err();
        assert!(
            error.to_string().contains("port"),
            "failed before controlled conflict: {error}"
        );
        assert_eq!(start["pid"], call("status", json!({}))["pid"]);
        drop(blocker);
        assert!(!panel.exists());
        fs::write(&panel, std::process::id().to_string()).unwrap();
        assert!(app.request("temporal.ext.openPanel", "{}").is_err());
        assert_eq!(
            fs::read_to_string(&panel).unwrap(),
            std::process::id().to_string()
        );
        fs::write(&panel, " \r\n").unwrap();
        let link = call("ext.openPanel", json!({}));
        assert_eq!(link, format!("http://127.0.0.1:{}/", ports[9]));
        let pid = listener(ports[9]);
        assert_eq!(call("ext.openPanel", json!({})), link);
        assert_eq!(listener(ports[9]), pid);
        assert_eq!(fs::read_to_string(&panel).unwrap().trim(), pid);
        let ui = legacy.join("app/temporal-ui");
        assert!(ui.join("ui-server").is_file());
        assert_eq!(ui.join("version.txt").exists(), download);
        if download {
            let version = fs::read_to_string(ui.join("version.txt")).unwrap();
            assert!(!version.trim().is_empty());
            assert!(ui.join(".flyenv-install.json").is_file());
            eprintln!("Temporal UI {} installed on first request", version.trim());
        }
        for kind in ["ui-out", "ui-error", "server-out", "server-error"] {
            let log = call("logs", json!({"kind":kind}));
            assert_eq!(log["exists"], true, "{kind}");
            assert!(Path::new(log["path"].as_str().unwrap()).starts_with(&base));
        }
        let until = Instant::now() + Duration::from_secs(25);
        while !fs::read_to_string(base.join(format!("temporal-{version}-start-out.log")))
            .unwrap()
            .contains("Temporal default namespace is ready")
        {
            assert!(
                Instant::now() < until,
                "unvisited CLI did not create namespace"
            );
            thread::sleep(Duration::from_millis(200));
        }
        let describe = Command::new(&cli)
            .args([
                "operator",
                "namespace",
                "describe",
                "--namespace",
                "default",
                "--address",
                &format!("127.0.0.1:{}", ports[0]),
            ])
            .output()
            .unwrap();
        assert!(
            describe.status.success(),
            "{}",
            String::from_utf8_lossy(&describe.stderr)
        );
        assert!(String::from_utf8_lossy(&describe.stdout).contains("default"));
        for db in ["default.db", "visibility.db"] {
            assert!(base.join("data").join(db).is_file());
        }
        eprintln!(
            "Server {}, panel {} reused, namespace read via unvisited CLI, both SQLite files exist",
            start["pid"], pid
        );
        if download {
            assert_eq!(call("stop", json!({}))["state"], "stopped");
        } else {
            // Force the companion's stop deadline to expire. Only this
            // private, registered child may be suspended. Resume before
            // asserting so a failure still allows normal shutdown.
            let panel_bin = ui.join("ui-server");
            assert_eq!(listener(ports[9]), pid);
            panel_signal(&pid, &panel_bin, "STOP");
            let request = Instant::now();
            let stopped = app.request("temporal.stop", "{}");
            let elapsed = request.elapsed();
            let records = [&primary, &registry, &panel].map(fs::read_to_string);
            panel_signal(&pid, &panel_bin, "CONT");
            let owner = listener(ports[0]);
            assert!(
                stopped
                    .unwrap_err()
                    .to_string()
                    .contains("Temporal UI has not exited")
            );
            assert!(elapsed >= Duration::from_secs(10));
            assert_eq!(owner, start["pid"].to_string());
            let [first, second, ui_pid] = records.map(Result::unwrap);
            assert_eq!(first.trim(), owner);
            assert_eq!(second.trim(), owner);
            assert_eq!(ui_pid.trim(), pid);
            assert_eq!(call("status", json!({}))["pid"], start["pid"]);
            assert_eq!(call("ext.openPanel", json!({})), link);
            let replacement = listener(ports[9]);
            assert_ne!(replacement, pid);
            assert_eq!(fs::read_to_string(&panel).unwrap().trim(), replacement);
            assert_eq!(listener(ports[0]), owner);
            eprintln!(
                "Panel stop timeout retained server {owner} and UI {pid}, reopened UI {replacement}"
            );
        }
        app.shutdown().unwrap();
        assert!(!primary.exists() && !registry.exists() && !panel.exists());
        for port in [ports[0], ports[1], ports[9]] {
            assert!(
                TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err(),
                "{port}"
            );
        }
    });
}

#[cfg(unix)]
#[test]
#[ignore = "Requires official platform binaries in FLYENV_GOVERNANCE_RELEASES"]
fn temporal_legacy_panel_and_hidden_cli() {
    temporal_panel("temporal_legacy_panel_and_hidden_cli", false);
}

#[cfg(unix)]
#[test]
#[ignore = "Requires official platform server and CLI plus GitHub access for UI releases"]
fn temporal_first_panel_download() {
    temporal_panel("temporal_first_panel_download", true);
}

#[test]
#[ignore = "Queries the original release catalogs"]
fn live_governance_feeds() {
    let temp = tempfile::tempdir().unwrap();
    let profile = temp.path().canonicalize().unwrap();
    let app = AppContext::open(profile.clone()).unwrap();
    let mut failed = Vec::new();
    for (module, _, _, _) in RELEASES {
        let route = format!("{module}.catalog");
        let result = app.request(&route, "{}");
        let text = match result {
            Ok(data) => data,
            Err(err) => {
                failed.push(format!("{module}: {err}"));
                continue;
            }
        };
        let rows: Vec<Value> = serde_json::from_str(&text).unwrap();
        assert!(!rows.is_empty());
        let file = profile.join(module).join("cache").join(CACHE);
        let saved = fs::metadata(&file).unwrap().modified().unwrap();
        assert_eq!(api(&app, &route, json!({})), json!(rows));
        assert_eq!(fs::metadata(&file).unwrap().modified().unwrap(), saved);
        eprintln!(
            "{module}: {} rows, {} cached",
            rows.len(),
            rows[0]["version"]
        );
    }
    app.shutdown().unwrap();
    assert!(failed.is_empty(), "{failed:?}");
}

#[cfg(unix)]
#[test]
fn desktop_command_bindings() {
    desktop("desktop_command_bindings", |profile, legacy| {
        let app = AppContext::open(profile.into()).unwrap();
        let home = env::current_dir().unwrap();
        let bash = home.join(".bashrc");
        let zsh = home.join(".zshrc");
        for (module, version, exe, _) in RELEASES {
            let bin = legacy.join("app").join(module).join(version).join(exe);
            fs::create_dir_all(bin.parent().unwrap()).unwrap();
            let banner = match module {
                "consul" => format!("Consul v{version}"),
                "etcd" => format!("etcd Version: {version}"),
                "rnacos" => format!("rnacos v{version}"),
                _ => format!("temporal version {version}"),
            };
            fs::write(&bin, format!("#!/bin/sh\nif [ \"$1\" = alias ]; then printf '<%s>' \"$@\"; else echo '{banner}'; fi\n")).unwrap();
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
            let installed = api(
                &app,
                "application.installed",
                json!({"mode":"refresh","targets":[{"module":module,"dirs":[]}]}),
            );
            assert_eq!(installed[0]["state"], "ready", "{module}: {installed}");
            let state = api(&app, "application.commandEnvironment", json!({}));
            assert_eq!(state["isolated"], false);
            let request = |version: &Value, enabled: bool, confirmed: bool| {
                json!({"module":module,
                "bin":bin,"revision":version["revision"],"enabled":enabled,"confirmed":confirmed})
            };
            let route = "application.setCommandPath";
            let previous = fs::read(&bash).ok();
            assert!(
                app.request(route, &request(&state, true, false).to_string())
                    .is_err()
            );
            assert_eq!(fs::read(&bash).ok(), previous);
            let bound = api(&app, route, request(&state, true, true));
            assert_eq!(bound["failures"], json!([]));
            let alias = api(
                &app,
                "application.changeAlias",
                json!({"module":module,"bin":bin,
                "name":"flyalias","id":null,"revision":bound["revision"],"confirmed":true}),
            );
            assert_eq!(alias["failures"], json!([]));
            let id = alias["aliases"][0]["id"].as_str().unwrap();
            let path = app.alias_for_reveal(id).unwrap();
            assert!(path.starts_with(profile) && path.is_file());
            assert!(
                fs::read_to_string(&zsh)
                    .unwrap()
                    .contains("FlyEnv managed commands")
            );
            let output = Command::new("/bin/bash")
                .env_clear().env("HOME",&home).env("PATH","/usr/bin:/bin")
                .args(["--norc","-c",r#". "$HOME/.bashrc"; test "$(command -v "$1")" -ef "$2" && flyalias alias 'a b' '*' ''"#, "bash",exe]).arg(&bin).output().unwrap();
            assert!(output.status.success(), "{module} {output:?}");
            assert_eq!(output.stdout, b"<alias><a b><*><>");
            let removed = api(
                &app,
                "application.changeAlias",
                json!({"module":module,"bin":bin,
                "name":null,"id":id,"revision":alias["revision"],"confirmed":true}),
            );
            assert!(!path.exists());
            let cleared = api(&app, route, request(&removed, false, true));
            assert_eq!(cleared["managed"], json!([]));
            assert!(bin.is_file());
            eprintln!(
                "{module}: managed PATH, alias executable, arguments, two shell profiles and removal checked"
            );
        }
        app.shutdown().unwrap();
    });
}
