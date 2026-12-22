#![cfg(target_os = "macos")]
//! Startup-group version routes with two independent external installations.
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
fn external_version_and_legacy_instance_copy() {
    let archive = PathBuf::from(env::var_os("FLYENV_TEST_NEO4J_ARCHIVE").unwrap());
    let java = PathBuf::from(env::var_os("FLYENV_TEST_NEO4J_JDK").unwrap())
        .canonicalize()
        .unwrap();
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let home = base.join("profile");
    let dirs = [base.join("community one"), base.join("community two")];
    let bins = dirs.each_ref().map(|dir| dir.join("bin/neo4j"));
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
    fs::rename(base.join("neo4j-community-5.26.35"), &dirs[0]).unwrap();
    checked(Command::new("/bin/cp").arg("-R").args(&dirs));
    let key = format!(
        "{:x}",
        Sha256::digest(dirs[0].as_os_str().as_encoded_bytes())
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
            instance.join(name).display()
        ));
    }
    let password = format!("local-{}", base.file_name().unwrap().to_string_lossy());
    let client = |cmd: &str| {
        let mut c = Command::new(dirs[0].join("bin").join(cmd));
        c.env_clear()
            .current_dir(&dirs[0])
            .env("HOME", &base)
            .env("JAVA_HOME", &java)
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .env("NEO4J_HOME", &dirs[0])
            .env("NEO4J_CONF", conf.parent().unwrap());
        c
    };
    drop(sockets);
    // Never let the app claim an old profile merely because it contains a known layout.
    let unowned = base.join("unowned");
    let foreign = unowned
        .join("neo4j/instances")
        .join(&key[..16])
        .join("conf/neo4j.conf");
    fs::create_dir_all(foreign.parent().unwrap()).unwrap();
    fs::write(&foreign, &legacy).unwrap();
    {
        let app = AppContext::open(unowned.clone()).unwrap();
        let error = app
            .request("neo4j.scan", &json!({"dirs":dirs}).to_string())
            .unwrap_err();
        assert_eq!(error.code, "ownership");
        assert_eq!(fs::read_to_string(foreign).unwrap(), legacy);
        assert!(!unowned.join("neo4j/instance.lock").exists());
        app.shutdown().unwrap();
    }
    let backup = base.join("offline");
    for first in [true, false] {
        let app = AppContext::open(home.clone()).unwrap();
        if first {
            call(
                &app,
                "javaPreferences.save",
                json!({"dirs":[java],"selected":"","notes":{}}),
            );
        }
        let rows = call(&app, "neo4j.scan", json!({"dirs":dirs}));
        for bin in &bins {
            assert!(
                rows.as_array()
                    .unwrap()
                    .iter()
                    .any(|r| r["bin"] == json!(bin)
                        && r["version"] == "5.26.35"
                        && r["source"] == "Custom"),
                "{rows}"
            );
        }
        if first {
            // Only populate an instance in a profile already claimed by the app.
            fs::create_dir_all(conf.parent().unwrap()).unwrap();
            fs::write(&conf, &legacy).unwrap();
            checked(client("neo4j-admin").args(["dbms", "set-initial-password", &password]));
            call(
                &app,
                "neo4jPreferences.save",
                json!({"dirs":dirs,"selected":bins[1],"notes":{}}),
            );
            call(
                &app,
                "neo4j.ext.setJavaBinding",
                json!({"bin":bins[0],"javaHome":java}),
            );
            let groups = call(&app, "startup-group.ext.groups", json!({}));
            call(
                &app,
                "startup-group.ext.saveGroup",
                json!({"revision":groups["revision"],"draft":{"name":"Graph","items":[{"id":"db","module":"neo4j","type":"service-version","versionPath":dirs[0],"versionBin":bins[0]}]}}),
            );
        }
        let groups = call(&app, "startup-group.ext.groups", json!({}));
        let bin = &groups["groups"][0]["items"][0]["versionBin"];
        assert_eq!(bin, &json!(bins[0]));
        if !first {
            let occupied = TcpListener::bind(("127.0.0.1", bolt)).unwrap();
            let err = app
                .request("neo4j.startVersion", &json!({"bin":bin}).to_string())
                .unwrap_err();
            assert_eq!(err.code, "port");
            assert!(occupied.local_addr().is_ok());
            assert_eq!(
                fs::read_to_string(backup.join("conf/neo4j.conf")).unwrap(),
                legacy
            );
        }
        let running = call(&app, "neo4j.startVersion", json!({"bin":bin}));
        eprintln!("first={first} http={http} bolt={bolt} {running}");
        assert_eq!(running["state"], "running");
        assert_eq!(&running["bin"], bin);
        assert_eq!(
            call(&app, "neo4j.ext.webUrl", json!({})),
            format!("http://127.0.0.1:{http}/")
        );
        assert_eq!(
            call(&app, "neo4jPreferences.get", json!({}))["selected"],
            json!(bins[1])
        );
        assert_eq!(
            app.request("neo4j.stopVersion", &json!({"bin":bins[1]}).to_string())
                .unwrap_err()
                .code,
            "superseded"
        );
        let query = if first {
            "CREATE (n:External {marker: 52635}) RETURN n.marker;"
        } else {
            "MATCH (n:External) RETURN n.marker;"
        };
        let result = checked(
            client("cypher-shell")
                .env("NEO4J_USERNAME", "neo4j")
                .env("NEO4J_PASSWORD", &password)
                .args([
                    "--address",
                    &format!("bolt://127.0.0.1:{bolt}"),
                    "--format",
                    "plain",
                    query,
                ]),
        );
        assert_eq!(result.lines().last(), Some("52635"));
        assert_eq!(
            call(&app, "neo4j.stopVersion", json!({"bin":bin}))["state"],
            "stopped"
        );
        app.shutdown().unwrap();
        drop(app);
        for port in [http, bolt] {
            assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
        }
        let normalized = fs::read_to_string(&conf).unwrap();
        assert!(normalized.starts_with(&legacy));
        assert_eq!(normalized.matches("server.directories.run=").count(), 1);
        if first {
            fs::write(&conf, &legacy).unwrap();
            fs::rename(&instance, &backup).unwrap();
            checked(
                Command::new("/bin/cp")
                    .arg("-R")
                    .arg(&backup)
                    .arg(&instance),
            );
        }
        assert_eq!(
            fs::read_to_string(backup.join("conf/neo4j.conf")).unwrap(),
            legacy
        );
    }
}
