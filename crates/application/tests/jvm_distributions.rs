//! Public version, discovery and removal routes for Java's two source tabs.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::Command,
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

fn catalog(path: &Path, rows: Value) {
    let file = if cfg!(target_arch = "aarch64") {
        "versions-mac-arm64.json"
    } else {
        "versions-mac-amd64.json"
    };
    fs::create_dir_all(path).unwrap();
    fs::write(path.join(file), rows.to_string()).unwrap();
}

fn archive(cache: &Path, name: &str, root: &str, executable: &str, stdout: &str) {
    let stage = tempfile::tempdir().unwrap();
    let bin = stage.path().join(root).join(executable);
    fs::create_dir_all(bin.parent().unwrap()).unwrap();
    fs::write(&bin, format!("#!/bin/sh\nprintf '%s\\n' '{stdout}'\n")).unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(
        Command::new("/usr/bin/tar")
            .current_dir(stage.path())
            .env("COPYFILE_DISABLE", "1")
            .arg("-czf")
            .arg(cache.join(format!("{name}.tar.gz")))
            .arg(root)
            .status()
            .unwrap()
            .success()
    );
}

fn install(app: &AppContext, module: &str, version: &str) {
    api(
        app,
        &format!("{module}.download"),
        json!({"version":version}),
    );
    let until = Instant::now() + Duration::from_secs(90);
    loop {
        let state = api(app, &format!("{module}.downloadStatus"), json!({}));
        if state["state"] == "installed" {
            return;
        }
        assert!(
            state["state"] != "error" && Instant::now() < until,
            "{state}"
        );
        thread::sleep(Duration::from_millis(15));
    }
}

#[test]
fn macos_java_vendor_and_maven_source_identity_survive_scan_and_checked_removal() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().canonicalize().unwrap();
    let app = AppContext::open(home.clone()).unwrap();
    // Acquire the lazy module leases before populating their private caches.
    api(&app, "javaPreferences.get", json!({}));
    api(&app, "mavenPreferences.get", json!({}));
    let arch = if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x64"
    };
    let jdk_url = format!("https://aka.ms/download-jdk/microsoft-jdk-21.0.7.1-macos-{arch}.tar.gz");
    let jdk = home.join("java/cache");
    // As in java-online-installed-status-test, equal releases from different vendors are independent.
    catalog(
        &jdk,
        json!([
            {"type":"openjdk","version":"21.0.7.1","url":jdk_url},
            {"type":"Java","version":"21.0.7.1","url":jdk_url}
        ]),
    );
    let jdk_bin = "Contents/Home/bin/java";
    archive(
        &jdk,
        "static-openjdk-21.0.7.1",
        "microsoft-21.jdk",
        jdk_bin,
        r#"openjdk version "21.0.7""#,
    );
    let mvn = home.join("maven/cache");
    let older = "https://archive.apache.org/dist/maven/maven-3/3.8.9/binaries/apache-maven-3.8.9-bin.tar.gz";
    let current = "https://dlcdn.apache.org/maven/maven-4/4.0.0-rc-7/binaries/apache-maven-4.0.0-rc-7-bin.tar.gz";
    catalog(
        &mvn,
        json!([{"version":"4.0.0-rc-7","url":current},{"version":"3.8.9","url":older}]),
    );
    archive(
        &mvn,
        "maven-3.8.9",
        "apache-maven-3.8.9",
        "bin/mvn",
        "Apache Maven 3.8.9",
    );
    for (module, key, package, exe, release, url) in [
        (
            "java",
            "openjdk-21.0.7.1",
            "static-openjdk-21.0.7.1",
            jdk_bin,
            "21.0.7",
            jdk_url.as_str(),
        ),
        ("maven", "3.8.9", "maven-3.8.9", "bin/mvn", "3.8.9", older),
    ] {
        let route = format!("{module}.catalog");
        assert!(
            app.request(
                &format!("{module}.download"),
                &json!({"version":key}).to_string()
            )
            .is_err()
        );
        let rows = api(&app, &route, json!({}));
        assert_eq!(rows.as_array().unwrap().len(), 2);
        assert!(
            rows.as_array()
                .unwrap()
                .iter()
                .all(|r| r["installed"] == false)
        );
        let row = rows
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["version"] == key)
            .unwrap();
        assert_eq!(row["url"], url);
        install(&app, module, key);
        let dir = home.join(module).join("packages").join(package);
        let bin = dir.join(exe);
        let receipt: Value =
            serde_json::from_slice(&fs::read(dir.join(".flyenv-install.json")).unwrap()).unwrap();
        assert_eq!(receipt["url"], url);
        let report = api(
            &app,
            "application.installed",
            json!({"mode":"refresh","targets":[{"module":module,"dirs":[]}]}),
        );
        let installs = report[0]["items"].as_array().unwrap();
        assert!(
            installs
                .iter()
                .any(|r| r["bin"] == json!(bin) && r["version"] == release),
            "{report}"
        );
        let rows = api(&app, &route, json!({}));
        let mut installed = rows
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["installed"] == true);
        let selected = installed.next().unwrap();
        assert_eq!(selected["version"], key);
        assert!(installed.next().is_none());
        // Opening the removal prompt only needs the admitted local receipt.
        // Make the feed path unusable and replace the entire tree with a copy at the same location.
        let inspect = format!("{module}.removalIdentity");
        let cache = home.join(module).join("cache");
        let moved = home.join(module).join("offline-feed");
        fs::rename(&cache, &moved).unwrap();
        fs::write(&cache, "offline").unwrap();
        assert_eq!(
            api(&app, &inspect, json!({"version": key})),
            selected["removalIdentity"]
        );
        assert!(api(&app, &inspect, json!({"version":"../outside"})).is_null());
        assert!(app.request(&inspect, "{}").is_err());
        let saved = dir.with_extension("saved");
        fs::rename(&dir, &saved).unwrap();
        fs::create_dir_all(bin.parent().unwrap()).unwrap();
        fs::copy(saved.join(exe), &bin).unwrap();
        fs::copy(
            saved.join(".flyenv-install.json"),
            dir.join(".flyenv-install.json"),
        )
        .unwrap();
        assert!(api(&app, &inspect, json!({"version":key})).is_null());
        let replaced = json!({"version":key, "confirmed":true, "confirmation":"Force Delete",
            "removalIdentity":selected["removalIdentity"]});
        assert!(
            app.request(&format!("{module}.uninstall"), &replaced.to_string())
                .is_err()
        );
        assert!(bin.is_file());
        fs::rename(&dir, home.join(module).join("changed-tree")).unwrap();
        fs::rename(&saved, &dir).unwrap();
        assert_eq!(
            api(&app, &inspect, json!({"version":key})),
            selected["removalIdentity"]
        );
        let remove = format!("{module}.uninstall");
        let mut args =
            json!({"version":key,"confirmed":true,"removalIdentity":selected["removalIdentity"]});
        assert!(app.request(&remove, &args.to_string()).is_err());
        args["confirmation"] = json!("Force Delete");
        let mut different = args.clone();
        different["removalIdentity"] = json!("stale");
        assert!(app.request(&remove, &different.to_string()).is_err());
        assert!(bin.is_file());
        api(&app, &remove, args);
        assert!(!dir.exists());
        assert!(api(&app, &inspect, json!({"version":key})).is_null());
        fs::remove_file(&cache).unwrap();
        fs::rename(&moved, &cache).unwrap();
        assert!(
            api(&app, &route, json!({}))
                .as_array()
                .unwrap()
                .iter()
                .all(|r| r["installed"] == false)
        );
    }
}

/// Opt in with FLYENV_JVM_FIXTURES pointing at a directory with the two
/// original .tar.gz downloads. Keep the offline tests small and deterministic.
#[cfg(target_arch = "aarch64")]
#[test]
#[ignore = "requires macOS arm64 Microsoft JDK and Apache Maven release archives"]
fn original_release_archives_install_probe_and_remove() {
    let fixtures = std::path::PathBuf::from(
        std::env::var_os("FLYENV_JVM_FIXTURES").expect("FLYENV_JVM_FIXTURES"),
    );
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().canonicalize().unwrap();
    let app = AppContext::open(home.clone()).unwrap();
    for (module, key, version, package, exe, url) in [
        (
            "java",
            "openjdk-21.0.13.1",
            "21.0.13.1",
            "static-openjdk-21.0.13.1",
            "Contents/Home/bin/java",
            "https://aka.ms/download-jdk/microsoft-jdk-21.0.13.1-macos-aarch64.tar.gz",
        ),
        (
            "maven",
            "3.9.16",
            "3.9.16",
            "maven-3.9.16",
            "bin/mvn",
            "https://dlcdn.apache.org/maven/maven-3/3.9.16/binaries/apache-maven-3.9.16-bin.tar.gz",
        ),
    ] {
        api(&app, &format!("{module}Preferences.get"), json!({}));
        let cache = home.join(module).join("cache");
        catalog(
            &cache,
            json!([{"version":version,"type":"openjdk","url":url}]),
        );
        let name = format!("{package}.tar.gz");
        fs::copy(fixtures.join(&name), cache.join(&name)).unwrap();
        let catalog = || api(&app, &format!("{module}.catalog"), json!({}));
        assert_eq!(catalog()[0]["version"], key);
        install(&app, module, key);
        let dir = home.join(module).join("packages").join(package);
        let bin = dir.join(exe);
        let report = api(
            &app,
            "application.installed",
            json!({"mode":"refresh","targets":[{"module":module,"dirs":[]}]}),
        );
        let match_row = report[0]["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["bin"] == json!(bin))
            .unwrap_or_else(|| panic!("{report}"));
        assert_eq!(match_row["version"], version);
        eprintln!(
            "{} {} discovered from {}",
            module, match_row["version"], match_row["source"]
        );
        let selected = catalog();
        assert_eq!(selected[0]["installed"], true);
        api(
            &app,
            &format!("{module}.uninstall"),
            json!({"version":key,"confirmation":"Force Delete","confirmed":true,"removalIdentity":selected[0]["removalIdentity"]}),
        );
        assert!(!dir.exists());
        assert_eq!(catalog()[0]["installed"], false);
    }
    app.shutdown().unwrap();
}

#[path = "jvm_distributions/vendors.rs"]
mod vendors;
