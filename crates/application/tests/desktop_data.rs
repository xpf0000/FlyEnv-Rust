//! Run the normal macOS entry against a private HOME. No import route, real
//! account, system Hosts changes or development profile is involved.
#![cfg(target_os = "macos")]
use flyenv_application::{AppContext, data_dir};
use flyenv_platform::paths::ServerPaths;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::Path,
    process::Command,
};

type Outcome = Result<(), Box<dyn std::error::Error>>;
#[path = "desktop_data/directories.rs"]
mod directories;
#[path = "desktop_data/llama.rs"]
mod llama;
#[path = "desktop_data/sites.rs"]
mod sites;

fn call(app: &AppContext, route: &str, input: Value) -> Value {
    let text = app
        .request(route, &input.to_string())
        .unwrap_or_else(|e| panic!("{route}: {e}"));
    serde_json::from_str(&text).unwrap()
}

fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn exercise(home: &Path, case: &str) -> Outcome {
    let support = home.join("Library/Application Support");
    let new = support.join("FlyEnv");
    let old = support.join("PhpWebStudy");
    let legacy_user = matches!(case, "both" | "old-user" | "override" | "isolated");
    let legacy_run = matches!(case, "both" | "old-run" | "override" | "isolated");
    let profile = if legacy_user { &old } else { &new };
    let library = home.join("Library");
    let run = if case == "override" {
        home.join("custom data")
    } else if legacy_run {
        library.join("PhpWebStudy")
    } else {
        library.join("FlyEnv")
    };
    fs::create_dir_all(&new)?;
    fs::create_dir_all(profile)?;
    fs::create_dir_all(library.join("FlyEnv/app"))?;
    if legacy_run {
        fs::create_dir_all(library.join("PhpWebStudy/app"))?;
    }
    let bin = run.join("app/bun/1.3.14/bun");
    fs::create_dir_all(bin.parent().unwrap())?;
    fs::write(&bin, "#!/bin/sh\necho 1.3.14\n")?;
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700))?;
    let custom = home.join("my versions");
    fs::create_dir(&custom)?;
    let path = profile.join("user.json");
    let mut original = json!({
        "server":{"bun":{"current":{"path":bin.parent(),"bin":bin,"version":"1.3.14","unknown":42}}},
        "setup":{"redis":{"dirs":[]},"lang":"zh","theme":"dark","hosts":{"write":false},
            "common":{"showItem":{"node":false,"bun":true,"extra-module":true}},
            "bun":{"dirs":[custom],"extra":3},"currentNodeTool":"fnm",
            "editorConfig":{"theme":"vs-light","fontSize":17,"lineHeight":1.8,"kept":1},
            "showTool":false,"autoHide":true,"unknown":"untouched"},
        "extra":[7,8]
    });
    if case == "old-user" {
        original["moduleOnboardingVersion"] = json!(0);
    }
    if case == "broken" {
        fs::write(&path, b"{not json")?;
    } else if case == "link" {
        fs::write(home.join("other.json"), b"{}")?;
        symlink(home.join("other.json"), &path)?;
    } else if case != "fresh" {
        fs::write(&path, serde_json::to_vec(&original)?)?;
    }
    if legacy_user {
        fs::write(new.join("user.json"), b"not the selected store")?;
    }
    let actual = data_dir()?;
    if case == "isolated" {
        assert_eq!(actual, home.join("isolated"));
        assert!(ServerPaths::for_profile(&actual)?.is_none());
        let app = AppContext::open(actual)?;
        assert_ne!(call(&app, "settings.get", json!({}))["theme"], "dark");
        call(&app, "settings.patch", json!({"theme":"light"}));
        assert_eq!(read(&path), original);
        app.shutdown()?;
        return Ok(());
    }
    assert_eq!(&actual, profile);
    assert_eq!(ServerPaths::for_profile(&actual)?.unwrap().run, run);
    assert!(!support.join("FlyEnv-Native-PoC").exists());
    let app = AppContext::open(actual.clone())?;
    if matches!(case, "broken" | "link") {
        let before = fs::read(&path)?;
        assert!(app.request("settings.get", "{}").is_err());
        assert!(
            app.request("settings.patch", r#"{"theme":"light"}"#)
                .is_err()
        );
        assert_eq!(fs::read(&path)?, before);
        app.shutdown()?;
        return Ok(());
    }
    let startup = call(&app, "settings.moduleStartup", json!({}));
    let expected = if matches!(case, "old-user" | "fresh") {
        0
    } else {
        1
    };
    assert_eq!(startup["onboardingVersion"], expected);
    if case == "fresh" {
        call(
            &app,
            "settings.completeOnboarding",
            json!({"onboardingVersion":1,"visibility":[{"module":"bun","visible":true}]}),
        );
        call(&app, "settings.patch", json!({"theme":"dark"}));
        assert_eq!(read(&path)["moduleOnboardingVersion"], 1);
        assert_eq!(read(&path)["setup"]["theme"], "dark");
        app.shutdown()?;
        return Ok(());
    }
    assert!(
        startup["visibility"]
            .as_array()
            .unwrap()
            .contains(&json!({"module":"node","visible":false}))
    );
    let prefs = call(&app, "settings.get", json!({"systemLocale":"en-US"}));
    assert_eq!(prefs["locale"], "zh-CN");
    assert_eq!(prefs["theme"], "dark");
    assert_eq!(prefs["showTool"], false);
    assert_eq!(prefs["autoHide"], true);
    assert_eq!(prefs["editorConfig"]["fontSize"], 17.0);
    assert_eq!(call(&app, "node.ext.currentNodeTool", json!({})), "fnm");
    let versions = call(&app, "bunPreferences.get", json!({}));
    assert_eq!(versions["dirs"], json!([custom]));
    assert_eq!(versions["selected"], json!(bin));
    assert_eq!(read(&path), original);
    if case == "both" {
        call(
            &app,
            "settings.patch",
            json!({"theme":"light","editorConfig":{"fontSize":18}}),
        );
        call(
            &app,
            "settings.setVisibility",
            json!({"modules":["node"],"visible":true}),
        );
        call(&app, "node.ext.currentNodeTool", json!({"tool":"nvm"}));
        call(
            &app,
            "bunPreferences.save",
            json!({"dirs":[],"selected":bin,"notes":{}}),
        );
        let saved = read(&path);
        assert_eq!(saved["setup"]["theme"], "light");
        assert_eq!(saved["setup"]["currentNodeTool"], "nvm");
        assert_eq!(saved["setup"]["editorConfig"]["fontSize"], 18.0);
        assert_eq!(saved["setup"]["editorConfig"]["kept"], 1);
        assert_eq!(saved["setup"]["common"]["showItem"]["node"], true);
        assert_eq!(saved["setup"]["common"]["showItem"]["extra-module"], true);
        assert_eq!(saved["setup"]["unknown"], "untouched");
        assert_eq!(saved["setup"]["bun"], json!({"dirs":[],"extra":3}));
        assert_eq!(saved["server"], original["server"]);
        assert_eq!(saved["extra"], original["extra"]);
        app.shutdown()?;
        drop(app);
        let reopened = AppContext::open(actual)?;
        assert_eq!(call(&reopened, "settings.get", json!({}))["theme"], "light");
        assert_eq!(
            call(&reopened, "bunPreferences.get", json!({}))["dirs"],
            json!([])
        );
        assert_eq!(
            call(&reopened, "node.ext.currentNodeTool", json!({})),
            "nvm"
        );
        reopened.shutdown()?;
    } else {
        app.shutdown()?;
    }
    if legacy_user {
        assert_eq!(fs::read(new.join("user.json"))?, b"not the selected store");
    }
    Ok(())
}

#[test]
fn desktop_opens_the_original_files_without_import() -> Outcome {
    const CHILD: &str = "FLYENV_DIRECT_DATA_TEST";
    if let Ok(case) = env::var(CHILD) {
        let home = env::current_dir()?;
        assert_eq!(env::var_os("HOME").as_deref(), Some(home.as_os_str()));
        assert!(
            home.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("flyenv-in-place-")
        );
        assert!(home.join("test-only").is_file());
        if case.starts_with("site-") {
            sites::verify(&home, &case)?;
        } else {
            exercise(&home, &case)?;
        }
        fs::write(home.join("passed"), "")?;
        return Ok(());
    }
    let mut failed = Vec::new();
    for case in [
        "both",
        "old-user",
        "old-run",
        "new",
        "override",
        "isolated",
        "fresh",
        "link",
        "broken",
        "site-disabled",
        "site-empty",
        "site-broken",
        "site-link",
        "site-directory-link",
        "site-existing",
        "site-missing",
        "site-replaced",
        "site-encrypted",
        "site-nginx",
        "site-nginx-edit",
        "site-nginx-name",
        "site-nginx-link",
        "site-nginx-ambiguous",
        "site-nginx-rollback",
        "site-nginx-shared",
        "site-nginx-address",
        "site-nginx-park",
        "site-nginx-shared-main",
        "site-nginx-handwritten",
        "site-nginx-custom",
        "site-nginx-foreign",
        "site-nginx-id-foreign",
        "site-nginx-mixed",
        "site-nginx-port",
        "site-nginx-redirected",
        "site-nginx-review",
        "site-nginx-reserved",
        "site-options",
        "site-bad-parent",
        "site-hardlink",
        "site-duplicate",
        "site-big",
        "site-oversized",
        "site-conflict",
        "site-native-race",
        "site-pinned",
    ] {
        if case == "site-encrypted" && env::var_os("FLYENV_LEGACY_SITE_ENCRYPTED").is_none() {
            continue;
        }
        let tmp = tempfile::Builder::new()
            .prefix("flyenv-in-place-")
            .tempdir()?;
        let home = tmp.path().canonicalize()?;
        fs::write(home.join("test-only"), "")?;
        let mut child = Command::new(env::current_exe()?);
        child
            .env_clear()
            .args([
                "--exact",
                "desktop_opens_the_original_files_without_import",
                "--nocapture",
            ])
            .current_dir(&home)
            .env(CHILD, case)
            .env("HOME", &home)
            .env("CFFIXED_USER_HOME", &home)
            .env("PATH", "/usr/bin:/bin");
        if case == "site-encrypted" {
            child.env(
                "FLYENV_LEGACY_SITE_ENCRYPTED",
                env::var_os("FLYENV_LEGACY_SITE_ENCRYPTED").unwrap(),
            );
        }
        if case == "override" {
            child.env("FLYENV_DATA_ROOT", home.join("custom data"));
        }
        if case == "isolated" {
            child.env("FLYENV_POC_HOME", home.join("isolated"));
        }
        println!("case {case}");
        if !child.status()?.success() || !home.join("passed").is_file() {
            failed.push(case);
        } else if case == "site-pinned" {
            fs::remove_file(home.join("passed"))?;
            fs::remove_file(home.join("Library/PhpWebStudy/server/host.json"))?;
            if !child.env(CHILD, "site-pin-restart").status()?.success()
                || !home.join("passed").is_file()
            {
                failed.push("site-pin-restart");
            }
        }
    }
    assert!(failed.is_empty(), "failed layouts {failed:?}");
    Ok(())
}

#[test]
#[ignore = "tests/parity/desktop-storage/run.py creates a temporary Electron database"]
fn opens_electron_projects_and_notes() -> Outcome {
    let home = std::path::PathBuf::from(env::var("FLYENV_IDB_FIXTURE")?);
    assert!(
        home.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("flyenv-idb-test-")
    );
    let case = env::var("FLYENV_IDB_CASE")?;
    if env::var_os("FLYENV_IDB_CHILD").is_none() {
        let status = Command::new(env::current_exe()?)
            .env_clear()
            .args([
                "--ignored",
                "--exact",
                "opens_electron_projects_and_notes",
                "--nocapture",
            ])
            .env("FLYENV_IDB_CHILD", "yes")
            .env("JAVA_HOME", home.join("test-jdk"))
            .env("FLYENV_IDB_FIXTURE", &home)
            .env("FLYENV_IDB_CASE", case)
            .env("HOME", &home)
            .env("CFFIXED_USER_HOME", &home)
            .env("PATH", "/usr/bin:/bin")
            .current_dir(&home)
            .status()?;
        assert!(status.success() && home.join("checked").is_file());
        return Ok(());
    }
    assert_eq!(home, env::current_dir()?);
    let root = data_dir()?;
    assert_eq!(root, home.join("Library/Application Support/PhpWebStudy"));
    let directories = matches!(case.as_str(), "directories" | "defaults");
    if directories || case == "locked" {
        directories::prepare(&home, case == "defaults")?;
    }
    if case == "locked" {
        fs::rename(
            home.join("Library/PhpWebStudy/server"),
            home.join("disconnected"),
        )?;
    }
    if case == "log" {
        let sql = home.join("Library/PhpWebStudy/server/mysql");
        fs::create_dir_all(&sql)?;
        fs::write(sql.join("my-8.4.cnf"), OLD_SQL)?;
    }
    let app = AppContext::open(root.clone())?;
    if directories {
        directories::verify(&app, &home, &root, case == "defaults", false)?;
        app.shutdown()?;
        drop(app);
        let reopened = AppContext::open(root.clone())?;
        assert_eq!(
            call(&reopened, "tomcatPreferences.get", json!({}))["selected"],
            json!(home.join("dist/tomcat/bin/catalina.sh"))
        );
        reopened.shutdown()?;
        fs::write(home.join("checked"), "")?;
        return Ok(());
    }
    let native = root.join("bun/projects.json");
    let state = read(&root.join("desktop-storage/state.json"));
    let groups_file = root.join("startup-group/flyenv-startup-groups.json");
    assert_eq!(
        state["localStorage"],
        if case == "bad-shapes" {
            "partial"
        } else {
            "complete"
        }
    );
    assert_eq!(read(&root.join("hosts/site-project.json")), "tomcat");
    if case == "fallback-locked" {
        assert_eq!(state["indexedDb"], "busy");
        assert_eq!(
            app.request("python.ext.projects", "{}").unwrap_err().code,
            "storageInUse"
        );
        assert!(!root.join("python/projects.json").exists());
    } else if matches!(
        case.as_str(),
        "redirect" | "redirect-root" | "corrupt" | "manifest-cut" | "missing-wal" | "locked"
    ) {
        assert_eq!(
            state["indexedDb"],
            if case == "locked" { "busy" } else { "retry" }
        );
        let code = if case == "locked" {
            directories::verify(&app, &home, &root, false, true)?;
            "storageInUse"
        } else {
            "desktopStorage"
        };
        for route in [
            "bun.ext.projects",
            "bun.ext.groupProjects",
            "startup-group.ext.groups",
        ] {
            assert_eq!(app.request(route, "{}").unwrap_err().code, code);
        }
        for route in ["bun.ext.projectStop", "node.ext.package"] {
            assert_eq!(
                app.request(route, r#"{"id":"old"}"#).unwrap_err().code,
                code,
                "{route}"
            );
        }
        assert!(!root.join("node/projects.json").exists());
        assert!(!native.exists() && !groups_file.exists());
        assert_eq!(
            read(&root.join("tools/app.tools.json"))["jsonSplitWidth"],
            720
        );
        assert_eq!(call(&app, "hosts.ext.siteProject", json!({})), "tomcat");
    } else if matches!(case.as_str(), "fallback" | "empty" | "fallback-db") {
        assert!(!native.exists() && !groups_file.exists());
        let projects = call(&app, "python.ext.projects", json!({}));
        if case.starts_with("fallback") {
            assert_eq!(state["indexedDb"], "missing");
            assert_eq!(projects["items"][0]["id"], "stale-fallback");
        } else {
            assert_eq!(state["indexedDb"], "complete");
            assert_eq!(projects["items"], json!([]));
        }
    } else if case.starts_with("llama") {
        assert_eq!(state["indexedDb"], "complete");
        llama::verify(&root, &case)?;
    } else if case == "partial-note" {
        assert_eq!(state["indexedDb"], "partial");
        assert_eq!(
            state["items"]["flyenv-installed-version-notes/node"],
            "failed"
        );
        let mut prefs = call(&app, "bunPreferences.get", json!({}));
        assert_eq!(prefs["notes"].as_object().unwrap().len(), 1);
        prefs["notes"] = json!({});
        call(&app, "bunPreferences.save", prefs);
        app.shutdown()?;
        drop(app);
        assert_eq!(fs::read(root.join("node/unknown"))?, b"do not replace");
        fs::rename(root.join("node"), home.join("parked"))?;
        let reopened = AppContext::open(root.clone())?;
        assert_eq!(
            call(&reopened, "bunPreferences.get", json!({}))["notes"],
            json!({})
        );
        assert_eq!(
            call(&reopened, "nodePreferences.get", json!({}))["notes"][r#"["node","24.14.0","/tmp/node/bin/node","/tmp/node"]"#],
            "node 24"
        );
        assert_eq!(
            read(&root.join("desktop-storage/state.json"))["indexedDb"],
            "complete"
        );
        reopened.shutdown()?;
        fs::write(home.join("checked"), "")?;
        return Ok(());
    } else if matches!(case.as_str(), "bad-shapes" | "oversize") {
        assert_eq!(state["indexedDb"], "partial");
        assert_eq!(state["items"]["flyenv-java-projects"], "failed");
        assert_eq!(state["items"]["flyenv-startup-groups"], "failed");
        if case == "bad-shapes" {
            assert_eq!(state["items"]["PWS-CONF-STORE"], "failed");
            assert_eq!(state["items"]["flyenv-search-history-key"], "failed");
        }
        assert!(!root.join("java/projects.json").exists() && !groups_file.exists());
        assert_eq!(
            call(&app, "bun.ext.projects", json!({}))["items"][0]["id"],
            "first"
        );
        assert!(app.request("java.ext.projects", "{}").is_err());
        assert!(app.request("startup-group.ext.groups", "{}").is_err());
    } else if case == "partial" {
        assert!(app.request("java.ext.projects", "{}").is_err());
        assert!(!root.join("java/projects.json").exists());
        assert_eq!(
            read(&root.join("podman-projects.json"))["mirrors"],
            json!(["registry.example.test"])
        );
        assert_eq!(state["items"]["flyenv-podman-compose-list"], "failed");
        assert_eq!(state["items"]["flyenv-podman-mirrors"], "imported");
        assert_eq!(state["indexedDb"], "partial");
        assert_eq!(
            call(&app, "bun.ext.projects", json!({}))["items"][0]["id"],
            "first"
        );
        assert_eq!(
            call(&app, "startup-group.ext.groups", json!({}))["defaultStartupGroupId"],
            "grp"
        );
    } else if case == "existing" {
        assert_eq!(state["indexedDb"], "complete");
        assert_eq!(state["items"]["flyenv-bun-projects"], "existing");
        assert_eq!(
            call(&app, "bun.ext.projects", json!({}))["items"],
            json!([])
        );
        assert_eq!(read(&root.join("node-common-config.json")), false);
        assert_eq!(
            read(&root.join("tools/app.tools.json")),
            json!({"color":"red","jsonSplitWidth":720})
        );
        assert_eq!(
            call(&app, "java.ext.projects", json!({}))["items"][0]["id"],
            "latest-java"
        );
    } else {
        if case == "log" {
            verify_sql_desktop(&app, &home, &root)?;
        }
        let list = call(&app, "bun.ext.projects", json!({}));
        assert_eq!(list["items"].as_array().unwrap().len(), 2);
        assert_eq!(list["items"][0]["id"], "first");
        assert_eq!(list["items"][0]["comment"], "中文 🌏");
        assert_eq!(list["items"][1]["projectPort"], 3000);
        assert_eq!(
            call(&app, "java.ext.projects", json!({}))["items"][0]["id"],
            "latest-java"
        );
        assert_eq!(
            call(&app, "python.ext.projects", json!({}))["items"],
            json!([])
        );
        assert_eq!(
            call(&app, "zig.ext.projects", json!({}))["items"][0]["comment"],
            "字".repeat(7000)
        );
        let key = r#"["bun","1.2.23","/tmp/Second/bin/bun","/tmp/Second"]"#;
        let mut prefs = call(&app, "bunPreferences.get", json!({}));
        assert_eq!(prefs["notes"], json!({(key):"已验证"}));
        assert!(native.exists());
        assert!(root.join("bun/preferences.json").exists());
        assert_eq!(read(&root.join("node-common-config.json")), true);
        assert_eq!(read(&root.join("nginx-common-config.json")), false);
        assert_eq!(read(&root.join("hosts/site-project.json")), "tomcat");
        assert_eq!(
            read(&root.join("tools/app.tools.json"))["jsonSplitWidth"],
            720
        );
        assert_eq!(
            read(&root.join("tools/image-compress.json"))["trialStart"],
            456
        );
        assert_eq!(
            read(&root.join("tools/flyenv-search-history-key.json")),
            json!(["12345", "8000"])
        );
        assert_eq!(
            read(&root.join("kafka/flyenv-kafka-java-bindings.json"))["/synthetic/kafka"]["javaMajor"],
            17
        );
        assert_eq!(
            read(&root.join("podman-projects.json"))["mirrors"],
            json!(["registry.example.test"])
        );
        assert_eq!(
            call(&app, "podman.ext.projects", json!({}))["projects"][0]["id"],
            "compose-1"
        );
        assert_eq!(
            call(&app, "tools.ext.jsonSplit", json!({}))["hasSavedWidth"],
            true
        );
        assert_eq!(
            call(&app, "hosts.ext.siteLogKind", json!({})),
            "nginx-error"
        );
        let go = call(&app, "golang.ext.projects", json!({}));
        assert_eq!(go["items"][0]["binBin"], "/tmp/go/bin/go");
        assert_eq!(go["items"][0]["binVersion"], "1.24.0");
        assert_eq!(go["items"][0]["binPath"], "/tmp/go");
        for (flag, version, bin, path, note) in [
            (
                "kafka",
                "3.2.0",
                "/tmp/kafka/bin/kafka-server-start.sh",
                "/tmp/kafka",
                "plugin",
            ),
            (
                "mysql",
                "8.4.6",
                "/tmp/db/bin/mysqld",
                "/tmp/db",
                "database",
            ),
        ] {
            let prefs = read(&root.join(flag).join("preferences.json"));
            assert_eq!(
                prefs["notes"][json!([flag, version, bin, path]).to_string()],
                note
            );
        }
        let tomcat = call(&app, "tomcatPreferences.get", json!({}));
        assert_eq!(
            tomcat["notes"],
            json!({
                r#"["tomcat","11.0.2","/tmp/second/bin/catalina.sh","/tmp/second"]"#: "exact"
            })
        );
        let held = read(&root.join("desktop-storage/flyenv-installed-version-notes.json"));
        assert_eq!(
            held[r#"["tomcat","11.0.2","/tmp/tomcat/bin/startup.sh","/tmp/tomcat"]"#],
            "old launcher"
        );
        assert_eq!(
            held[r#"["tomcat","11.0.2","/tmp/second/bin/startup.sh","/tmp/second"]"#],
            "do not overwrite"
        );
        assert_eq!(read(&root.join("opensearch-common-config.json")), true);
        assert_eq!(
            read(&root.join("opensearch/dev-mode.json")),
            json!({"/tmp/old/OpenSearch":true,"/tmp/new":false})
        );
        let groups = call(&app, "startup-group.ext.groups", json!({}));
        assert_eq!(groups["groups"][0]["items"][0]["projectId"], "first");
        // Startup groups resolve by the saved installation, independently of preferences.
        assert_eq!(
            groups["groups"][0]["items"][2]["versionBin"],
            "/tmp/tomcat/bin/catalina.sh"
        );
        assert_eq!(groups["groups"][0]["createdAt"], 1714651189123u64);
        assert_eq!(groups["groups"][0]["updatedAt"], 1724519452567u64);
        assert_eq!(groups["defaultStartupGroupId"], "grp");
        let tunnel = call(&app, "cloudflare-tunnel.ext.state", json!({}));
        let item = &tunnel["items"][0];
        assert_eq!(item["dns"][0]["subdomain"], "project");
        assert!(item["pid"].is_null() && item["busy"] == false);
        assert!(
            !tunnel.to_string().contains("PRIVATE_FIXTURE_VALUE")
                && !tunnel.to_string().contains("EPHEMERAL")
        );
        assert!(
            !read(&root.join("cloudflare-tunnel/tunnels.json"))
                .to_string()
                .contains("EPHEMERAL")
        );
        assert_eq!(
            call(&app, "nginxPreferences.get", json!({}))["notes"][r#"["nginx","1.25.1","/tmp/nginx/sbin/nginx","/tmp/nginx"]"#],
            "old server"
        );
        assert_eq!(
            call(&app, "golangPreferences.get", json!({}))["notes"][r#"["golang","1.24.0","/tmp/go/bin/go","/tmp/go"]"#],
            "go 1.24"
        );
        assert!(!state.to_string().contains("PRIVATE_FIXTURE_VALUE"));
        assert_eq!(state["indexedDb"], "complete", "{state}");
        assert_eq!(state["localStorage"], "complete");
        assert_eq!(state["items"]["flyenv-plugin-mysql-cluster-v1"], "expired");
        assert_eq!(
            read(&root.join("desktop-storage/flyenv-ai-custom-prompt.json"))["lang"],
            "中文"
        );
        assert_eq!(
            read(&root.join("desktop-storage/flyenv-ai-chat-list.json"))["data"]["keep"],
            "direct"
        );
        assert!(!root.join("malicious").exists());
        assert!(!home.join("bad-common-config.json").exists());
        assert!(
            !root
                .join("desktop-storage/flyenv-plugin-mysql-cluster-v1.json")
                .exists()
        );
        for path in [
            root.join("desktop-storage/flyenv-mysql-manage-key.json"),
            native.clone(),
        ] {
            assert_eq!(path.metadata()?.permissions().mode() & 0o077, 0);
        }
        let request = json!({"revision":list["revision"],"id":"first","index":1});
        let next = call(&app, "bun.ext.moveProject", request.clone());
        assert_ne!(next["revision"], list["revision"]);
        assert_eq!(read(&native)[1]["custom"]["numbers"]["30500"], "number");
        assert_eq!(
            read(&native)[1]["custom"]["extra"],
            json!([1.25, null, -11, "café"])
        );
        assert!(
            app.request("bun.ext.moveProject", &request.to_string())
                .is_err()
        );
        prefs["notes"] = json!({});
        call(&app, "bunPreferences.save", prefs);
        app.shutdown()?;
        drop(app);
        let reopened = AppContext::open(root)?;
        assert_eq!(
            call(&reopened, "bun.ext.projects", json!({}))["items"],
            next["items"]
        );
        assert_eq!(
            call(&reopened, "bunPreferences.get", json!({}))["notes"],
            json!({})
        );
        reopened.shutdown()?;
        fs::write(home.join("checked"), "")?;
        return Ok(());
    }
    app.shutdown()?;
    fs::write(home.join("checked"), "")?;
    Ok(())
}

const OLD_SQL: &str = "[mysqld]\nport=19306\ndatadir=/Volumes/Offline/SQL\n";

fn verify_sql_desktop(app: &AppContext, home: &Path, root: &Path) -> Outcome {
    let dirs = [home.join("sql 1/bin"), home.join("sql 2/bin")];
    for dir in &dirs {
        fs::create_dir_all(dir)?;
        for name in ["mysqld", "mysql"] {
            let path = dir.join(name);
            fs::write(
                &path,
                "#!/bin/sh\ntest \"$*\" = '--no-defaults -V' || exit 1\necho 'mysqld  Ver 8.4.6 for macOS'\n",
            )?;
            fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
        }
    }
    let one = dirs[0].join("mysqld");
    let two = dirs[1].join("mysqld");
    flyenv_core::user_config::edit(root, |data| {
        flyenv_core::user_config::set(
            data,
            &["server", "mysql", "current"],
            json!({"version":"8.4.6","path":dirs[1].parent()}),
        )?;
        flyenv_core::user_config::set(data, &["setup", "mysql", "dirs"], json!(dirs))
    })?;
    let generation = call(app, "mysql.status", json!({}))["generation"].clone();
    let request = |bin: &Path| json!({"bin":bin,"user":"root","generation":generation});
    let route = "mysql.ext.savedPassword";
    assert!(app.request(route, &request(&one).to_string()).is_err());
    let scan = call(
        app,
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":"mysql","dirs":dirs}]}),
    );
    for bin in [&one, &two] {
        assert!(
            scan[0]["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["bin"] == json!(bin))
        );
    }
    let mut prefs = call(app, "mysqlPreferences.get", json!({}));
    assert_eq!(
        prefs["selected"],
        json!(two),
        "old release plus directory resolves only the second installation"
    );
    assert_eq!(prefs["dirs"], json!(dirs));
    prefs["selected"] = json!(one);
    call(app, "mysqlPreferences.save", prefs);
    let current = read(&root.join("user.json"))["server"]["mysql"]["current"].clone();
    assert_eq!(current["bin"], json!(dirs[0].join("mysqld_safe")));
    assert_eq!(
        call(app, "mysqlPreferences.get", json!({}))["selected"],
        json!(one)
    );
    assert!(call(app, route, request(&one)) == "PRIVATE_FIXTURE_VALUE");
    assert!(call(app, route, request(&two)) == "FIXTURE_2");
    let mut change = request(&one);
    change["password"] = json!("fixture-updated");
    assert_eq!(call(app, "mysql.ext.savePassword", change), true);
    assert!(call(app, route, request(&one)) == "fixture-updated");
    assert!(call(app, route, request(&two)) == "FIXTURE_2");
    let file = fs::read_dir(root.join("mysql"))?
        .flatten()
        .find(|f| {
            f.file_name()
                .to_string_lossy()
                .starts_with("management-bin-")
        })
        .unwrap()
        .path();
    assert_eq!(file.metadata()?.permissions().mode() & 0o077, 0);
    let settings = read(&file);
    assert_eq!(settings["directory"], json!(home.join("backups")));
    assert_eq!(settings["notes"]["test"], json!(["root", "标记"]));
    let sql = home.join("Library/PhpWebStudy/server/mysql");
    let old = sql.join("my-8.4.cnf");
    let original = OLD_SQL;
    let cfg = call(app, "mysql.configRead", json!({}));
    assert_eq!(cfg["path"], json!(old));
    assert_eq!(cfg["text"], original);
    let check = || app.request("mysql.check", &json!({"bin":one}).to_string());
    assert_eq!(check().unwrap_err().code, "ownership");
    assert!(!root.join("mysql/my-8.4.cnf").exists());
    assert!(!root.join("mysql/data-8.4").exists());
    assert_eq!(fs::read_to_string(&old)?, original);
    fs::rename(&old, sql.join("held.cnf"))?;
    assert!(check().is_err());
    assert!(!root.join("mysql/my-8.4.cnf").exists());
    Ok(())
}
