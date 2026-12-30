//! The same public version and configuration routes used by the desktop.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use flyenv_core::download::github_release::CACHE;
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant},
};

const RELEASES: [(&str, &str, &str, &str); 4] = [
    (
        "elasticsearch",
        "8.19.27",
        "bin/elasticsearch",
        "elasticsearch-8.19.27-darwin-aarch64.tar.gz",
    ),
    ("meilisearch", "1.24.0", "meilisearch", "meilisearch-1.24.0"),
    (
        "typesense",
        "30.2",
        "typesense-server",
        "typesense-server-30.2-darwin-arm64.tar.gz",
    ),
    (
        "zincsearch",
        "0.4.10",
        "zincsearch",
        "zincsearch_0.4.10_darwin_arm64.tar.gz",
    ),
];

fn api(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}

fn expected_url(module: &str, v: &str) -> String {
    let arm = cfg!(target_arch = "aarch64");
    match module {
        "elasticsearch" => format!(
            "https://artifacts.elastic.co/downloads/elasticsearch/elasticsearch-{v}-darwin-{}.tar.gz",
            if arm { "aarch64" } else { "x86_64" }
        ),
        "meilisearch" => format!(
            "https://github.com/meilisearch/meilisearch/releases/download/v{v}/meilisearch-macos-{}",
            if arm { "apple-silicon" } else { "amd64" }
        ),
        "typesense" => format!(
            "https://dl.typesense.org/releases/{v}/typesense-server-{v}-darwin-{}.tar.gz",
            if arm { "arm64" } else { "amd64" }
        ),
        "zincsearch" => {
            let os = if matches!(
                v,
                "0.4.0"
                    | "0.4.1"
                    | "0.4.2"
                    | "0.4.3"
                    | "0.4.4"
                    | "0.4.5"
                    | "0.4.6"
                    | "0.4.7"
                    | "0.4.8"
            ) {
                "Darwin"
            } else {
                "darwin"
            };
            format!(
                "https://github.com/zincsearch/zincsearch/releases/download/v{v}/zincsearch_{v}_{os}_{}.tar.gz",
                if arm { "arm64" } else { "x86_64" }
            )
        }
        _ => unreachable!(),
    }
}

fn package(path: &Path, module: &str, version: &str, executable: &str) {
    let stage = tempfile::tempdir().unwrap();
    let root = if module == "elasticsearch" {
        stage.path().join(format!("{module}-{version}"))
    } else {
        stage.path().to_owned()
    };
    let bin = root.join(executable);
    fs::create_dir_all(bin.parent().unwrap()).unwrap();
    let (banner, exit) = match module {
        "elasticsearch" => {
            for name in [
                "bin/elasticsearch-env",
                "jdk.app/Contents/Home/bin/java",
                "lib/elasticsearch-8.19.27.jar",
                "config/elasticsearch.yml",
                "config/log4j2.properties",
                "config/jvm.options",
            ] {
                let path = root.join(name);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, "# test\n").unwrap();
            }
            (format!("Version: {version}, Build: tar"), 0)
        }
        "typesense" => (format!("Typesense {version}"), 1),
        "meilisearch" => (format!("meilisearch {version}"), 0),
        "zincsearch" => (format!("Zinc version v{version}"), 0),
        _ => unreachable!(),
    };
    fs::write(&bin, format!("#!/bin/sh\necho '{banner}'\nexit {exit}\n")).unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
    if module == "meilisearch" {
        fs::copy(&bin, path).unwrap();
    } else {
        assert!(
            Command::new("/usr/bin/tar")
                .current_dir(stage.path())
                .env("COPYFILE_DISABLE", "1")
                .arg("-czf")
                .arg(path)
                .arg(if module == "elasticsearch" {
                    "elasticsearch-8.19.27"
                } else {
                    executable
                })
                .status()
                .unwrap()
                .success()
        );
    }
}

fn wait_for_install(app: &AppContext, module: &str, v: &str) {
    let until = Instant::now() + Duration::from_secs(150);
    loop {
        let status = api(app, &format!("{module}.downloadStatus"), json!({}));
        assert_eq!(status["version"], v);
        if status["state"] == "installed" {
            return;
        }
        assert!(
            Instant::now() < until
                && matches!(
                    status["state"].as_str(),
                    Some("installing" | "verifying" | "downloading")
                ),
            "{module} {status}"
        );
        thread::sleep(Duration::from_millis(25));
    }
}

fn restore_release_note(app: &AppContext, module: &str, version: &str, bin: &Path, dir: &Path) {
    let backup = tempfile::tempdir().unwrap();
    let path = backup.path().canonicalize().unwrap().join("notes.json");
    let key = json!([module, version, bin, dir]).to_string();
    let note = json!({"format":"flyenv-installed-version-notes","version":1,
                      "notes":{(key):"release-specific note"}});
    fs::write(&path, note.to_string()).unwrap();
    let preview = api(app, "settings.previewLegacyVersions", json!({"notes":path}));
    assert_eq!(preview["modules"][0]["notes"], 1);
    let result = api(
        app,
        "settings.applyLegacyVersions",
        json!({"token":preview["token"]}),
    );
    assert_eq!(result["modules"][0]["notes"], 1, "{result}");
    let saved = api(app, &format!("{module}Preferences.get"), json!({}));
    assert_eq!(
        saved["notes"], note["notes"],
        "{module} must preserve the version and installation"
    );
}

fn lifecycle(fixtures: Option<&Path>) {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().canonicalize().unwrap();
    let app = AppContext::open(home.clone()).unwrap();
    for (module, v, executable, file) in RELEASES {
        let call = |name: &str, args| api(&app, &format!("{module}.{name}"), args);
        call("status", json!({}));
        let cache = home.join(module).join("cache");
        fs::create_dir_all(&cache).unwrap();
        fs::write(cache.join(CACHE), json!([v]).to_string()).unwrap();
        let ext = if module == "meilisearch" {
            ""
        } else {
            ".tar.gz"
        };
        let archive = cache.join(format!("{module}-{v}{ext}"));
        if let Some(root) = fixtures {
            fs::copy(root.join(file), &archive).unwrap();
        } else {
            package(&archive, module, v, executable);
        }
        let download = format!("{module}.download");
        let request = json!({"version":v});
        assert!(app.request(&download, &request.to_string()).is_err());
        let rows = call("catalog", json!({}));
        assert_eq!(rows.as_array().unwrap().len(), 1);
        assert_eq!(rows[0]["url"], expected_url(module, v));
        assert_eq!(rows[0]["installed"], false);
        assert!(
            app.request(&download, r#"{"version":"../outside"}"#)
                .is_err()
        );
        call("download", request.clone());
        wait_for_install(&app, module, v);
        let dir = home
            .join(module)
            .join("packages")
            .join(format!("{module}-{v}"));
        let bin = dir.join(executable);
        assert!(bin.is_file(), "{module}");
        if fixtures.is_some() && module == "elasticsearch" {
            assert!(
                Command::new("/usr/bin/codesign")
                    .args(["--verify", "--deep", "--strict"])
                    .arg(dir.join("jdk.app"))
                    .status()
                    .unwrap()
                    .success(),
                "The original JDK signature must survive unpacking"
            );
        }
        let scan = || {
            api(
                &app,
                "application.installed",
                json!({"mode":"refresh","targets":[{"module":module,"dirs":[]}]}),
            )
        };
        let result = scan();
        assert!(
            result[0]["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["bin"] == json!(bin) && r["version"] == v),
            "{module} {result}"
        );
        restore_release_note(&app, module, v, &bin, &dir);
        if module == "elasticsearch" {
            api(
                &app,
                "elasticsearchPreferences.save",
                json!({"selected":bin,"dirs":[],"notes":{}}),
            );
            let target = call("ext.documentTarget", json!({"bin":bin}));
            assert_eq!(target["enabled"], true);
            assert_eq!(target["directory"], json!(dir));
            // Every tab identifies the same selected distribution, never an unrelated private profile.
            for name in ["elasticsearch.yml", "jvm.options", "log4j2.properties"] {
                let file = dir.join("config").join(name);
                let id = format!("{}:{name}", target["id"].as_str().unwrap());
                let row = call("configRead", json!({"target":id}));
                assert_eq!(row["text"], fs::read_to_string(&file).unwrap());
                let edit = format!(
                    "{}\n# FlyEnv configuration round trip\n",
                    row["text"].as_str().unwrap()
                );
                let args = json!({"revision":row["revision"],"text":edit});
                call("configSave", args.clone());
                assert_eq!(fs::read_to_string(file).unwrap(), edit);
                assert!(
                    app.request("elasticsearch.configSave", &args.to_string())
                        .is_err()
                );
            }
            assert!(!dir.join("data").exists());
            if !dir.join("logs").exists() {
                fs::create_dir(dir.join("logs")).unwrap();
            }
            fs::write(dir.join("logs/elasticsearch.log"), "selected node log\n").unwrap();
            let key = format!("{}:elasticsearch.log", target["id"].as_str().unwrap());
            assert!(
                call("logs", json!({"kind":key}))
                    .to_string()
                    .contains("selected node log")
            );
        }
        let row = &call("catalog", json!({}))[0];
        assert_eq!(row["installed"], true);
        let key = &row["removalIdentity"];
        assert!(key.is_string());
        fs::remove_file(cache.join(CACHE)).unwrap();
        // A service scan can follow a change made outside the Static tab.
        // Reconcile that disk state without reloading an absent feed.
        let parked = home.join(module).join("parked");
        fs::rename(&dir, &parked).unwrap();
        let missing = &call("ext.localReleases", json!({}))[0];
        assert_eq!(missing["version"], v);
        assert_eq!(missing["installed"], false);
        assert!(missing["removalIdentity"].is_null());
        assert!(call("removalIdentity", request.clone()).is_null());
        fs::rename(&parked, &dir).unwrap();
        assert_eq!(&call("ext.localReleases", json!({}))[0], row);
        assert!(!cache.join(CACHE).exists());
        assert_eq!(call("removalIdentity", request.clone()), *key);
        let remove = format!("{module}.uninstall");
        let mut args = json!({"version":v,"confirmed":true,"removalIdentity":key});
        assert!(app.request(&remove, &args.to_string()).is_err());
        args["confirmation"] = json!("Force Delete");
        let mut stale = args.clone();
        stale["removalIdentity"] = json!("stale");
        assert!(app.request(&remove, &stale.to_string()).is_err());
        let data = home.join(module).join("indexes-do-not-delete");
        fs::write(&data, "preserve").unwrap();
        assert!(bin.is_file());
        call("uninstall", args);
        assert!(!dir.exists(), "{module}");
        assert_eq!(fs::read_to_string(data).unwrap(), "preserve");
        assert!(call("removalIdentity", request).is_null());
        eprintln!("{module} {v} installed, scanned and removed");
    }
}

#[test]
fn public_static_sources_scan_and_remove_only_the_confirmed_installation() {
    lifecycle(None);
}

#[test]
#[cfg(target_arch = "aarch64")]
#[ignore = "FLYENV_SEARCH_FIXTURES contains the four original macOS arm64 releases"]
fn official_search_packages() {
    lifecycle(Some(Path::new(
        &std::env::var_os("FLYENV_SEARCH_FIXTURES").unwrap(),
    )));
}

const CONFIG_FILES: [(&str, &str, &str); 3] = [
    (
        "meilisearch",
        "meilisearch.toml",
        "meilisearch.default.toml",
    ),
    (
        "typesense",
        "typesense-server.ini",
        "typesense-server.ini.default",
    ),
    ("zincsearch", "zincsearch.env", "zincsearch.env.default"),
];

#[test]
fn default_copy_failure_keeps_the_primary_file_and_does_not_repeat_setup() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().canonicalize().unwrap();
    let app = AppContext::open(home.clone()).unwrap();
    for (module, main, default) in CONFIG_FILES {
        let root = home.join(module);
        // Establish the private owner's marker before simulating a collision.
        // An unowned nonempty module root must still be rejected on open.
        api(&app, &format!("{module}.status"), json!({}));
        assert!(!root.join(main).exists());
        let conflict = root.join(default);
        fs::create_dir(&conflict).unwrap();
        fs::write(conflict.join("keep"), "existing").unwrap();
        let route = format!("{module}.configRead");
        assert!(app.request(&route, "{}").is_err(), "{module}");
        let primary = root.join(main);
        assert!(
            primary.is_file(),
            "{module} must publish the live file first"
        );
        let content = fs::read(&primary).unwrap();
        assert!(!content.is_empty());
        assert_eq!(fs::read(conflict.join("keep")).unwrap(), b"existing");
        assert!(api(&app, &route, json!({}))["text"].is_string());
        assert_eq!(fs::read(primary).unwrap(), content);
    }
}

#[test]
fn main_files_are_lazy_and_do_not_recreate_a_missing_default_on_read() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().canonicalize().unwrap();
    let app = AppContext::open(home.clone()).unwrap();
    for (module, main, default) in CONFIG_FILES {
        let root = home.join(module);
        api(&app, &format!("{module}.status"), json!({}));
        assert!(
            !root.join(main).exists() && !root.join(default).exists(),
            "{module}"
        );
        let read = || api(&app, &format!("{module}.configRead"), json!({}));
        let before = read();
        assert!(root.join(main).is_file() && root.join(default).is_file());
        fs::remove_file(root.join(default)).unwrap();
        assert_eq!(read()["text"], before["text"]);
        assert!(!root.join(default).exists());
    }
}

// ServerPaths is initialized once per process. A subprocess keeps the desktop
// fixture's HOME, launch preferences and app discovery out of the test runner.
#[test]
fn selected_desktop_profile_reuses_legacy_packages_configs_and_log_names() {
    use std::env;
    if env::var_os("FLYENV_DESKTOP_SEARCH_FIXTURE").is_none() {
        let temp = tempfile::Builder::new()
            .prefix("flyenv-desktop-search-")
            .tempdir()
            .unwrap();
        let home = temp.path().canonicalize().unwrap();
        let status = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "selected_desktop_profile_reuses_legacy_packages_configs_and_log_names",
                "--nocapture",
            ])
            .current_dir(&home)
            .env("HOME", &home)
            .env("ZDOTDIR", &home)
            .env("FLYENV_DESKTOP_SEARCH_FIXTURE", "1")
            .env_remove("PORTABLE_EXECUTABLE_DIR")
            .env_remove("FLYENV_DATA_ROOT")
            .env_remove("FLYENV_POC_HOME")
            .status()
            .unwrap();
        assert!(status.success() && home.join("passed").is_file());
        return;
    }
    let home = env::current_dir().unwrap();
    assert_eq!(env::var_os("HOME").unwrap(), home.as_os_str());
    assert!(
        home.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("flyenv-desktop-search-")
    );
    let profile = flyenv_platform::paths::macos_default_root(&home);
    let run = home.join("Library/PhpWebStudy");
    let server = run.join("server");
    let cache = server.join("cache");
    fs::create_dir_all(&cache).unwrap();
    let app = AppContext::open(profile.clone()).unwrap();
    for (module, version, executable, file) in RELEASES {
        let call = |name: &str, args| api(&app, &format!("{module}.{name}"), args);
        let (relative, archive) = match module {
            "elasticsearch" => (
                format!("{module}/v{version}"),
                format!("static-elasticsearch-{version}.tar.gz"),
            ),
            "meilisearch" => (
                format!("{module}-{version}"),
                format!("meilisearch-{version}"),
            ),
            "typesense" => (
                format!("{module}/{version}"),
                format!("typesense-{version}.tar.gz"),
            ),
            "zincsearch" => (
                format!("{module}/{version}"),
                if cfg!(target_arch = "aarch64") {
                    file.to_string()
                } else {
                    file.replace("arm64", "x86_64")
                },
            ),
            _ => unreachable!(),
        };
        call("status", json!({}));
        let catalog = profile.join(module).join("cache");
        fs::create_dir_all(&catalog).unwrap();
        fs::write(catalog.join(CACHE), json!([version]).to_string()).unwrap();
        package(&cache.join(archive), module, version, executable);
        let request = json!({"version":version});
        assert_eq!(call("catalog", json!({}))[0]["installed"], false);
        call("download", request.clone());
        wait_for_install(&app, module, version);
        let dir = run.join("app").join(relative);
        let bin = dir.join(executable);
        assert!(bin.is_file(), "{module}");
        let listed = call("catalog", json!({}));
        assert_eq!(listed[0]["installed"], true);
        assert_eq!(listed[0]["managed"], true);
        fs::remove_file(dir.join(".flyenv-install.json")).unwrap();
        let old = call("catalog", json!({}));
        assert_eq!(old[0]["installed"], true);
        assert_eq!(old[0]["managed"], true);
        assert_ne!(old[0]["removalIdentity"], listed[0]["removalIdentity"]);
        let scan = call("scan", json!({"dirs":[]}));
        assert!(
            scan.as_array()
                .unwrap()
                .iter()
                .any(|row| row["bin"] == json!(bin) && row["version"] == version),
            "{module}: {scan}"
        );
        api(
            &app,
            &format!("{module}Preferences.save"),
            json!({"selected":bin,"dirs":[],"notes":{}}),
        );
        let base = server.join(module);
        fs::create_dir_all(&base).unwrap();
        let (doc, log, kind, contents) = match module {
            "elasticsearch" => {
                let target = call("ext.documentTarget", json!({"bin":bin}));
                let id = target["id"].as_str().unwrap();
                (
                    dir.join("config/elasticsearch.yml"),
                    dir.join("logs/elasticsearch.log"),
                    format!("{id}:elasticsearch.log"),
                    "# original yaml\n".to_owned(),
                )
            }
            "meilisearch" => {
                let target = call("ext.documentTarget", json!({"bin":bin}));
                (
                    base.join("meilisearch.toml"),
                    base.join(format!("meilisearch-{version}-start-error.log")),
                    target["stderrKind"].as_str().unwrap().into(),
                    "http_addr = \"localhost:7700\"\n".into(),
                )
            }
            "typesense" => (
                base.join("typesense-server.ini"),
                base.join("log/typesense.log"),
                "server".into(),
                format!(
                    "[server]\napi-key = xyz\ndata-dir = {}/data\napi-port = 8108\nenable-cors = true\ncors-domains = *\n",
                    base.display()
                ),
            ),
            "zincsearch" => (
                base.join("zincsearch.env"),
                base.join(format!("zincsearch-{version}-start-out.log")),
                "start-out".into(),
                format!(
                    "ZINC_SERVER_PORT=4080\nZINC_DATA_PATH={}/data\n",
                    base.display()
                ),
            ),
            _ => unreachable!(),
        };
        fs::create_dir_all(log.parent().unwrap()).unwrap();
        fs::write(&log, "selected log\n").unwrap();
        fs::write(&doc, &contents).unwrap();
        let file = call("configRead", json!({}));
        assert_eq!(file["path"], json!(doc), "{module}");
        let edit = format!("{}# round trip\n", file["text"].as_str().unwrap());
        call(
            "configSave",
            json!({"text":edit,"revision":file["revision"]}),
        );
        assert_eq!(
            fs::read_to_string(&doc).unwrap(),
            format!("{contents}# round trip\n")
        );
        assert!(call("configDefault", json!({})).is_null());
        assert!(!base.join("data").exists());
        let chunk = call("logs", json!({"kind":kind}));
        assert_eq!(chunk["text"], "selected log\n", "{module}");
        let args = json!({"version":version,"confirmed":true,"removalIdentity":old[0]["removalIdentity"],"confirmation":"Force Delete"});
        call("uninstall", args);
        assert!(!dir.exists());
        if module != "elasticsearch" {
            assert!(doc.exists() && log.exists());
        }
        eprintln!("legacy {module} desktop path, config, logs and receipt-less removal verified");
    }
    app.shutdown().unwrap();
    fs::write(home.join("passed"), "").unwrap();
}

#[test]
#[ignore = "fetch the four original public FlyEnv catalogs from an empty cache"]
fn live_search_feeds_validate_each_asset_and_reuse_cached_versions() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().canonicalize().unwrap();
    let app = AppContext::open(home.clone()).unwrap();
    let mut failures = vec![];
    for (module, _, _, _) in RELEASES {
        let endpoint = format!("{module}.catalog");
        let result = app.request(&endpoint, "{}");
        let text = match result {
            Ok(text) => text,
            Err(error) => {
                failures.push(format!("{module}: {error}"));
                continue;
            }
        };
        let rows = serde_json::from_str::<Vec<Value>>(&text).unwrap();
        assert!(!rows.is_empty(), "{module}");
        for row in &rows {
            let v = row["version"].as_str().unwrap();
            assert_eq!(row["url"], expected_url(module, v));
        }
        let path = home.join(module).join("cache").join(CACHE);
        let initial = path.metadata().unwrap().modified().unwrap();
        let list: Vec<String> = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(list.len(), rows.len());
        assert_eq!(api(&app, &endpoint, json!({})), json!(rows));
        assert_eq!(path.metadata().unwrap().modified().unwrap(), initial);
        eprintln!(
            "{module} validated {} sources, identical second read",
            list.len()
        );
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn static_rows_own_independent_workers_and_rejoin_after_a_catalog_refresh() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().canonicalize().unwrap();
    let app = AppContext::open(home.clone()).unwrap();
    let call = |name: &str, args| api(&app, &format!("meilisearch.{name}"), args);
    call("status", json!({}));
    let cache = home.join("meilisearch/cache");
    fs::create_dir_all(&cache).unwrap();
    fs::write(cache.join(CACHE), br#"["1.51.0","1.24.0"]"#).unwrap();
    let slow = cache.join("meilisearch-1.51.0");
    fs::write(
        &slow,
        "#!/bin/sh\n/bin/sleep 4\necho 'meilisearch 1.51.0'\n",
    )
    .unwrap();
    package(
        &cache.join("meilisearch-1.24.0"),
        "meilisearch",
        "1.24.0",
        "meilisearch",
    );
    call("catalog", json!({}));
    let first = json!({"version":"1.51.0"});
    let second = json!({"version":"1.24.0"});
    call("download", first.clone());
    assert!(
        app.request("meilisearch.download", &first.to_string())
            .is_err()
    );
    call("download", second);
    wait_for_install(&app, "meilisearch", "1.24.0");
    let rows = call("catalog", json!({}));
    assert!(
        rows.as_array()
            .unwrap()
            .iter()
            .any(|row| row["version"] == "1.24.0" && row["installed"] == true)
    );
    let state = |version: &str| {
        let rows = call("ext.transfers", json!({}));
        rows.as_array()
            .unwrap()
            .iter()
            .find(|r| r["version"] == version)
            .unwrap()["state"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert_ne!(state("1.51.0"), "installed");
    assert_eq!(state("1.24.0"), "installed");
    assert!(
        app.request("meilisearch.ext.cancelTransfer", r#"{"version":"1.99.0"}"#)
            .is_err()
    );
    call("ext.cancelTransfer", first.clone());
    let deadline = Instant::now() + Duration::from_secs(6);
    while state("1.51.0") != "cancelled" {
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(40));
    }
    assert!(
        !home
            .join("meilisearch/packages/meilisearch-1.51.0")
            .exists()
    );
    assert!(
        home.join("meilisearch/packages/meilisearch-1.24.0/meilisearch")
            .is_file()
    );
    package(&slow, "meilisearch", "1.51.0", "meilisearch");
    call("download", first);
    wait_for_install(&app, "meilisearch", "1.51.0");
    assert_eq!(state("1.51.0"), "installed");
    assert_eq!(state("1.24.0"), "installed");
}

fn local_installation(home: &Path, name: &str, banner: &str, status: u8) -> std::path::PathBuf {
    let dir = tempfile::Builder::new()
        .prefix("binary-")
        .tempdir_in(home)
        .unwrap()
        .keep();
    let bin = dir.join(name);
    if name == "bin/elasticsearch" {
        for relative in [
            "bin/elasticsearch-env",
            "jdk.app/Contents/Home/bin/java",
            "lib/elasticsearch-8.19.27.jar",
        ] {
            let file = dir.join(relative);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, "fixture").unwrap();
        }
    }
    fs::write(&bin, format!("#!/bin/sh\n[ \"$1\" = --version ] || [ \"$1\" = version ] || exit 4\necho '{banner}' >&2\nexit {status}\n")).unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
    bin
}

fn discover(app: &AppContext, module: &str, bin: &Path) -> Option<String> {
    let rows = api(
        app,
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":module,"dirs":[bin.parent().unwrap()]}]}),
    );
    rows[0]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["bin"] == json!(bin))
        .and_then(|row| row["version"].as_str())
        .map(str::to_owned)
}

#[path = "search_engines/discovery.rs"]
mod discovery;

#[test]
fn meilisearch_directory_choice_is_lazy_and_config_failure_does_not_create_a_working_directory() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let home = root.join("home");
    let app = AppContext::open(home.clone()).unwrap();
    let module = home.join("meilisearch");
    let dir = root.join("custom");
    fs::create_dir(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    let bin = local_installation(&root, "meilisearch", "meilisearch 1.24.0", 0);
    assert_eq!(
        discover(&app, "meilisearch", &bin).as_deref(),
        Some("1.24.0")
    );
    assert_eq!(
        app.picked_service_data_directory("meilisearch", &bin, &dir)
            .unwrap(),
        dir
    );
    let target = api(&app, "meilisearch.ext.documentTarget", json!({"bin":bin}));
    assert_eq!(target["directory"], json!(dir));
    for path in ["meilisearch.toml", "meilisearch.default.toml", "1.24"] {
        assert!(!module.join(path).exists(), "{path}");
    }
    let other = local_installation(&root, "meilisearch", "meilisearch 1.24.0", 0);
    assert_eq!(
        discover(&app, "meilisearch", &other).as_deref(),
        Some("1.24.0")
    );
    api(
        &app,
        "meilisearchPreferences.save",
        json!({"selected":other,"dirs":[other.parent().unwrap()],"notes":{}}),
    );
    fs::create_dir(module.join("meilisearch.toml")).unwrap();
    assert!(
        app.request("meilisearch.start", &json!({"bin":other}).to_string())
            .is_err()
    );
    assert!(!module.join("1.24").exists());
}

#[test]
fn typesense_log_failure_keeps_the_index_directory_absent() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let home = root.join("home");
    let app = AppContext::open(home.clone()).unwrap();
    let bin = local_installation(&root, "typesense-server", "Typesense 29.1", 1);
    assert_eq!(discover(&app, "typesense", &bin).as_deref(), Some("29.1"));
    api(
        &app,
        "typesensePreferences.save",
        json!({"selected":bin,"dirs":[bin.parent().unwrap()],"notes":{}}),
    );
    let module = home.join("typesense");
    fs::write(module.join("log"), "keep").unwrap();
    assert!(
        app.request("typesense.start", &json!({"bin":bin}).to_string())
            .is_err()
    );
    assert!(module.join("typesense-server.ini").is_file());
    assert!(!module.join("data").exists());
    assert_eq!(fs::read(module.join("log")).unwrap(), b"keep");
}

#[test]
fn meilisearch_unknown_scalars_and_section_errors_do_not_overwrite_the_file() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().canonicalize().unwrap();
    let app = AppContext::open(home.clone()).unwrap();
    api(&app, "meilisearch.configRead", json!({}));
    let path = home.join("meilisearch/meilisearch.toml");
    let text = "log_level = \"INFO\"\nlog_level_extra = \"a=b\"\n";
    fs::write(&path, text).unwrap();
    let file = api(&app, "meilisearch.configRead", json!({}));
    assert_eq!(file["text"], text);
    let edit = text.replace("INFO", "WARN");
    let save = json!({"text":edit,"revision":file["revision"]});
    let error = app
        .request("meilisearch.configSave", &save.to_string())
        .unwrap_err();
    assert_eq!(error.code, "config");
    assert_eq!(fs::read_to_string(&path).unwrap(), text);
    // The current redaction layer only accepts scalar fields. An unsupported
    // section cannot be returned unmasked or overwritten by an older draft.
    let nested = format!("{text}[custom]\nmessage = \"left=right\"\n");
    fs::write(&path, &nested).unwrap();
    let error = app.request("meilisearch.configRead", "{}").unwrap_err();
    assert_eq!(error.code, "config");
    assert!(!error.message.contains("left=right"));
    assert!(
        app.request("meilisearch.configSave", &save.to_string())
            .is_err()
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), nested);
}
