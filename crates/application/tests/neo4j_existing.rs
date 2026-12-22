#![cfg(target_os = "macos")]
//! Read an offline graph created by neo4j-admin before opening the application.
use flyenv_application::AppContext;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    net::{TcpListener, TcpStream},
    path::PathBuf,
    process::Command,
};

fn call(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}

fn checked(command: &mut Command) -> String {
    let out = command.output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
#[ignore = "Official Neo4j Community 5.26.35 archive and macOS JDK 21"]
fn externally_imported_database_survives_restart() {
    let archive = PathBuf::from(env::var_os("FLYENV_TEST_NEO4J_ARCHIVE").unwrap());
    let java = PathBuf::from(env::var_os("FLYENV_TEST_NEO4J_JDK").unwrap())
        .canonicalize()
        .unwrap();
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let home = base.join("profile");

    let install = base.join("neo4j-community-5.26.35");
    let bin = install.join("bin/neo4j");
    let backup = base.join("offline");
    fs::create_dir_all(backup.join("conf")).unwrap();
    assert_eq!(
        format!("{:x}", Sha256::digest(fs::read(&archive).unwrap())),
        "974b2233bcfe9e7527dbe9aa2e4e5bb648f84156af55d8e986b946dcbb07822b"
    );
    checked(
        Command::new("/usr/bin/tar")
            .current_dir(&base)
            .arg("-xzf")
            .arg(archive),
    );
    let key = format!(
        "{:x}",
        Sha256::digest(install.as_os_str().as_encoded_bytes())
    );
    let instance = home.join("neo4j/instances").join(&key[..16]);
    let conf = instance.join("conf/neo4j.conf");
    let sockets = [0, 1].map(|_| TcpListener::bind(("127.0.0.1", 0)).unwrap());
    let [http, bolt] = sockets.each_ref().map(|s| s.local_addr().unwrap().port());
    // Only the four directories emitted by the original fork/module/Neo4j/index.ts.
    let mut legacy = format!(
        "# legacy copy\nserver.default_listen_address=127.0.0.1\nserver.http.listen_address=127.0.0.1:{http}\nserver.bolt.listen_address=127.0.0.1:{bolt}\nserver.http.enabled=true\nserver.bolt.enabled=true\nserver.memory.heap.initial_size=512m\nserver.memory.heap.max_size=512m\nserver.memory.pagecache.size=256m\ndbms.usage_report.enabled=false\n"
    );
    for name in ["data", "logs", "import", "plugins"] {
        legacy.push_str(&format!(
            "server.directories.{name}={}\n",
            backup.join(name).display()
        ));
    }
    let password = format!("local-{}", base.file_name().unwrap().to_string_lossy());
    let client = |cmd: &str, root: &std::path::Path| {
        let mut c = Command::new(install.join("bin").join(cmd));
        c.env_clear()
            .current_dir(&install)
            .env("HOME", &base)
            .env("JAVA_HOME", &java)
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .env("NEO4J_HOME", &install)
            .env("NEO4J_CONF", root.join("conf"));
        c
    };
    fs::write(backup.join("conf/neo4j.conf"), &legacy).unwrap();
    let nodes = base.join("nodes.csv");
    fs::write(
        &nodes,
        ":ID,marker:string,:LABEL\n1,offline-52635,External\n",
    )
    .unwrap();
    checked(client("neo4j-admin", &backup).args([
        "database",
        "import",
        "full",
        "--threads=2",
        "--max-off-heap-memory=256m",
        &format!("--nodes={}", nodes.display()),
    ]));
    checked(client("neo4j-admin", &backup).args(["dbms", "set-initial-password", &password]));
    assert!(!home.exists());
    assert!(backup.join("data/databases/neo4j/neostore").is_file());
    let original = digest(&backup);
    drop(sockets);
    for first in [true, false] {
        let app = AppContext::open(home.clone()).unwrap();
        let rows = call(&app, "neo4j.scan", json!({"dirs":[install]}));
        assert!(
            rows.as_array()
                .unwrap()
                .iter()
                .any(|r| r["bin"] == json!(bin))
        );
        if first {
            assert!(!instance.exists());
            fs::create_dir_all(instance.parent().unwrap()).unwrap();
            checked(
                Command::new("/bin/cp")
                    .arg("-R")
                    .arg(&backup)
                    .arg(&instance),
            );
            assert_eq!(digest(&instance), original);
            fs::write(
                &conf,
                legacy.replace(backup.to_str().unwrap(), instance.to_str().unwrap()),
            )
            .unwrap();
            call(
                &app,
                "javaPreferences.save",
                json!({"dirs":[java],"selected":"","notes":{}}),
            );
            call(
                &app,
                "neo4jPreferences.save",
                json!({"dirs":[install],"selected":bin,"notes":{}}),
            );
        }
        let selected = call(&app, "neo4jPreferences.get", json!({}))["selected"].clone();
        assert_eq!(selected, json!(bin));
        let active = call(&app, "neo4j.start", json!({"bin":selected}));
        assert_eq!(active["state"], "running");
        assert_eq!(active["bin"], selected);
        let result = checked(
            client("cypher-shell", &instance)
                .env("NEO4J_USERNAME", "neo4j")
                .env("NEO4J_PASSWORD", &password)
                .args([
                    "--address",
                    &format!("bolt://127.0.0.1:{bolt}"),
                    "--format",
                    "plain",
                    "MATCH (n:External) RETURN n.marker;",
                ]),
        );
        assert_eq!(result.lines().last(), Some("\"offline-52635\""));
        eprintln!(
            "preparedByApp=false first={first} http={http} bolt={bolt} pid={} marker=offline-52635 readBack={}",
            active["pid"],
            result.lines().last().unwrap()
        );
        assert_eq!(call(&app, "neo4j.stop", json!({}))["state"], "stopped");
        if first {
            let data = instance.join("data");
            let original_data = instance.join("saved-data");
            fs::rename(&data, &original_data).unwrap();
            call(&app, "neo4j.configRead", json!({}));
            call(&app, "neo4j.logs", json!({"kind":"neo4j.log"}));
            assert!(
                !data.exists(),
                "reading documents recreated the graph directory"
            );
            let reject = || {
                let err = app
                    .request("neo4j.start", &json!({"bin":selected}).to_string())
                    .unwrap_err();
                assert_eq!(err.code, "ownership");
                assert!(TcpStream::connect(("127.0.0.1", bolt)).is_err());
            };
            reject();
            assert!(!data.exists());
            fs::create_dir(&data).unwrap();
            fs::write(data.join("precious"), "keep").unwrap();
            let before = digest(&data);
            reject();
            assert_eq!(digest(&data), before);
            fs::rename(&data, instance.join("foreign")).unwrap();
            std::os::unix::fs::symlink(&original_data, &data).unwrap();
            reject();
            fs::remove_file(&data).unwrap();
            fs::rename(original_data, data).unwrap();
        }
        app.shutdown().unwrap();
        drop(app);
        for port in [http, bolt] {
            assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
        }
        assert_eq!(digest(&backup), original);
    }
}

// Include relative names, sizes and all file contents, not mutable timestamps.
fn digest(root: &std::path::Path) -> [u8; 32] {
    let mut hash = Sha256::new();
    let mut entries = fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<Vec<_>>();
    entries.sort();
    for path in entries {
        let name = path.file_name().unwrap().as_encoded_bytes();
        hash.update(name.len().to_be_bytes());
        hash.update(name);
        assert!(!path.is_symlink());
        if path.is_dir() {
            hash.update(b"d");
            hash.update(digest(&path));
        } else {
            hash.update(b"f");
            let mut file = fs::File::open(&path).unwrap();
            hash.update(file.metadata().unwrap().len().to_be_bytes());
            std::io::copy(&mut file, &mut hash).unwrap();
        }
    }
    hash.finalize().into()
}
