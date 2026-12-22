//! Scan release jars without a JVM. Probe launchers only at service preflight.
#![cfg(target_os = "macos")]
use flyenv_module_api::{
    module::{InstallationProvider, ServiceProvider},
    service::{Installation, ServiceAction},
};
use flyenv_neo4j::Neo4jModule;
use flyenv_platform::version_cache::VersionCache;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};

#[test]
fn cache_child() {
    let Some(dir) = std::env::var_os("FLYENV_NEO4J_CACHE_CHILD") else {
        return;
    };
    let root = PathBuf::from(dir);
    let cache = Arc::new(VersionCache::new(root.clone()));
    let candidate = Installation {
        version: "21.0.1".into(),
        bin: root.join("jdk/bin/java"),
        install_dir: root.join("jdk"),
        source: "Custom".into(),
        in_path: false,
        in_environment: false,
        aliases: vec![],
        components: Default::default(),
        paths: Default::default(),
    };
    let db = Neo4jModule::new(
        &root,
        cache.clone(),
        Default::default(),
        Arc::new(move |_| Ok(vec![candidate.clone()])),
    )
    .unwrap();
    let dirs = ["one", "two", "link", "failed"].map(|d| root.join(d));
    let report = db.scan_report_in_batch(&dirs, &Default::default()).unwrap();
    let rows: Vec<_> = report
        .items
        .iter()
        .filter(|row| row.bin.starts_with(&root))
        .collect();
    assert_eq!(
        rows.iter().map(|r| r.version.as_str()).collect::<Vec<_>>(),
        ["5.26.35", "5.26.10", "5.26.9"]
    );
    for row in rows {
        // Invalid PID storage prevents a service spawn after successful version verification.
        let err = db
            .control(ServiceAction::Start, Some(&row.bin))
            .unwrap_err();
        assert_eq!(
            err.code,
            if row.version == "5.26.35" {
                "version"
            } else {
                "ownership"
            },
            "{err}"
        );
    }
    cache.flush().unwrap();
}

fn script(path: &Path, body: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}

#[test]
fn cold_warm_and_replaced_launcher() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    script(
        &root.join("jdk/bin/java"),
        r#"echo 'openjdk version "21.0.1"' >&2"#,
    );
    for (dir, version, code) in [
        ("one", "5.26.9", 0),
        ("two", "5.26.10", 0),
        ("failed", "5.26.35", 1),
    ] {
        let folder = root.join(dir);
        fs::create_dir_all(folder.join("lib")).unwrap();
        fs::write(folder.join(format!("lib/neo4j-{version}.jar")), "").unwrap();
        fs::create_dir(folder.join("conf")).unwrap();
        fs::write(
            folder.join("conf/neo4j.conf"),
            "server.directories.run=outside\n",
        )
        .unwrap();
        script(
            &folder.join("bin/neo4j"),
            &format!(
                r#"[ "$1" = version ] || exit 2
echo probe >> count
echo 'Neo4j version {version}'
exit {code}"#
            ),
        );
    }
    fs::create_dir_all(root.join("link/bin")).unwrap();
    symlink(root.join("one/bin/neo4j"), root.join("link/bin/neo4j")).unwrap();
    let launch = |expected| {
        let status = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "cache_child", "--nocapture"])
            .env_clear()
            .env("HOME", &root)
            .env("PATH", "/usr/bin:/bin")
            .env("FLYENV_NEO4J_CACHE_CHILD", &root)
            .status()
            .unwrap();
        assert!(status.success());
        let counts = ["one", "two", "failed"].map(|d| {
            fs::read_to_string(root.join(d).join("count"))
                .unwrap()
                .lines()
                .count()
        });
        println!("probe counts {counts:?}");
        assert_eq!(counts, expected);
    };
    launch([1, 1, 1]);
    launch([1, 1, 2]);
    fs::copy(root.join("one/bin/neo4j"), root.join("replacement")).unwrap();
    fs::rename(root.join("replacement"), root.join("one/bin/neo4j")).unwrap();
    launch([2, 1, 3]);
}
