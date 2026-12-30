//! Legacy desktop evidence is sufficient to attempt a launch. A failed or
//! cancelled attempt must not take ownership of an unmarked index.
use super::*;

#[test]
fn desktop_check_failed_launch_and_cancel_leave_the_old_index_unclaimed() {
    if env::var_os("FLYENV_PRIVATE_TYPESENSE_TEST").is_some() {
        return private_profile();
    }
    let temp = tempfile::Builder::new()
        .prefix("flyenv-legacy-typesense-")
        .tempdir()
        .unwrap();
    let home = temp.path().canonicalize().unwrap();
    let result = std::process::Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "legacy::desktop_check_failed_launch_and_cancel_leave_the_old_index_unclaimed",
        ])
        .env("FLYENV_PRIVATE_TYPESENSE_TEST", "1")
        .current_dir(&home)
        .env("HOME", &home)
        .env("ZDOTDIR", &home)
        .env_remove("FLYENV_POC_HOME")
        .env_remove("FLYENV_DATA_ROOT")
        .env_remove("PORTABLE_EXECUTABLE_DIR")
        .status()
        .unwrap();
    assert!(result.success() && home.join("passed").is_file());
}

fn private_profile() {
    let home = env::current_dir().unwrap();
    assert_eq!(env::var_os("HOME").unwrap(), home.as_os_str());
    assert!(
        home.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("flyenv-legacy-typesense-")
    );
    let profile = flyenv_platform::paths::macos_default_root(&home);
    let run = home.join("Library/PhpWebStudy");
    let server = run.join("server/typesense");
    let dir = run.join("app/typesense/30.2");
    let bin = dir.join("typesense-server");
    let data = server.join("group/old-data");
    let log = server.join("log/typesense.log");
    let marker = data.join(".flyenv-release");
    let (api, peer) = ports();
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir_all(log.parent().unwrap()).unwrap();
    for name in ["log", "meta", "snapshot"] {
        fs::create_dir_all(data.join("state").join(name)).unwrap();
    }
    for name in ["meta/raft_meta", "log/log_meta"] {
        fs::write(data.join("state").join(name), "state").unwrap();
    }
    for name in ["db", "meta"] {
        let store = data.join(name);
        fs::create_dir(&store).unwrap();
        fs::write(store.join("IDENTITY"), "held").unwrap();
        fs::write(store.join("CURRENT"), "MANIFEST-000001\n").unwrap();
        fs::write(store.join("MANIFEST-000001"), "held").unwrap();
    }
    let ini = format!(
        "[server]\napi-key=fixture\ndata-dir={}\napi-port={api}\npeering-port={peer}\n",
        data.display()
    );
    let config = server.join("typesense-server.ini");
    fs::write(&config, &ini).unwrap();
    // The fixture listens only on the two private test ports. Return success
    // on /health, but never let an unauthenticated or different writer pass.
    fs::write(
        &bin,
        format!(
            r#"#!/usr/bin/python3
import sys,socket,pathlib,http.server
if '--version' in sys.argv:
    print('Typesense 30.2')
    sys.exit(1)
mode = pathlib.Path('mode').read_text()
if mode == 'exit':
    sys.exit(41)
class Probe(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path == '/health':
            self.send_response(200)
            self.end_headers()
            self.wfile.write(b'{{"ok":true}}')
        else:
            assert self.headers['X-TYPESENSE-API-KEY'] == 'fixture'
            self.send_response(403 if mode == 'denied' else 200)
            self.end_headers()
            version = '29.1' if mode == 'wrong' else '30.2'
            self.wfile.write(('{{"version":"'+version+'"}}').encode())
            pathlib.Path('probed').touch()
peer = socket.socket()
if mode != 'missing':
    peer.bind(('127.0.0.1', {peer}))
    peer.listen()
http.server.HTTPServer(('127.0.0.1', {api}), Probe).serve_forever()
"#
        ),
    )
    .unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    let app = AppContext::open(profile.clone()).unwrap();
    select(&app, &bin);
    let body = json!({"bin":bin}).to_string();
    // A fresh name must not take an older writer's sibling Raft store.
    // Check both a currently missing directory and an already empty one.
    let empty = data.with_file_name("other data");
    let state = data.with_file_name("otherdata").join("state");
    fs::create_dir_all(&state).unwrap();
    fs::write(state.join("unrelated"), "keep").unwrap();
    fs::write(
        &config,
        ini.replace(data.to_str().unwrap(), empty.to_str().unwrap()),
    )
    .unwrap();
    for exists in [false, true] {
        if exists {
            fs::create_dir(&empty).unwrap();
        }
        assert_eq!(
            app.request("typesense.start", &body).unwrap_err().code,
            "ownership"
        );
        assert_eq!(empty.exists(), exists);
        assert!(!empty.join(".flyenv-release").exists());
        assert_eq!(fs::read_to_string(state.join("unrelated")).unwrap(), "keep");
    }
    fs::write(&config, &ini).unwrap();
    let path = data.display();
    let history = format!(
        "I20261201 12:01:00.000000 99 typesense_server_utils.cpp:362] Starting Typesense 30.2\n\
         I20261201 12:01:01.000000 99 store.cpp:39] Initializing DB by opening state dir: {path}/db\n\
         I20261201 12:01:02.000000 99 store.cpp:39] Initializing DB by opening state dir: {path}/meta\n\
         I20261201 12:01:03.000000 99 http_server.cpp:180] Typesense has started listening on port {api}\n\
         I20261201 12:01:04.000000 99 typesense_server_utils.cpp:640] Bye.\n"
    );
    fs::write(&log, history.replace("30.2", "29.1")).unwrap();
    assert_eq!(
        app.request("typesense.start", &body).unwrap_err().code,
        "dataVersion"
    );
    fs::write(&log, "").unwrap();
    assert_eq!(
        app.request("typesense.start", &body).unwrap_err().code,
        "ownership"
    );
    fs::write(&log, history).unwrap();
    assert!(
        app.request("typesense.check", &body)
            .unwrap()
            .contains("30.2")
    );
    assert!(!marker.exists());
    fs::write(dir.join("mode"), "exit").unwrap();
    assert!(
        app.request("typesense.start", &body)
            .unwrap_err()
            .message
            .contains("41")
    );
    assert!(!marker.exists());
    app.shutdown().unwrap();
    drop(app);

    for mode in ["wrong", "denied", "missing"] {
        let app = AppContext::open(profile.clone()).unwrap();
        select(&app, &bin);
        fs::write(dir.join("mode"), mode).unwrap();
        let probed = dir.join("probed");
        std::thread::scope(|scope| {
            let request = scope.spawn(|| app.request("typesense.start", &body));
            let deadline = Instant::now() + Duration::from_secs(12);
            while !probed.exists() && !request.is_finished() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(25));
            }
            std::thread::sleep(Duration::from_millis(140));
            app.shutdown().unwrap();
            assert!(request.join().unwrap().is_err());
            assert!(probed.exists(), "no authenticated request for {mode}");
            fs::remove_file(&probed).unwrap();
        });
        gone(api);
        gone(peer);
        assert!(!marker.exists());
        assert_eq!(
            fs::read_to_string(data.join("meta/IDENTITY")).unwrap(),
            "held"
        );
        assert_eq!(fs::read_to_string(&config).unwrap(), ini);
    }
    fs::write(home.join("passed"), "").unwrap();
}
