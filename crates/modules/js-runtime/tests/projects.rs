#![cfg(target_os = "macos")]
use flyenv_js_runtime::{JsRuntimeModule, Runtime};
use flyenv_module_api::{
    module::{InstallationProvider, SoftwareModule},
    package_catalog::PackageSource,
    preferences::{VersionPreferences, VersionPreferencesProvider},
};
use flyenv_platform::version_cache::VersionCache;
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};

fn module(root: &Path, runtime: Runtime) -> JsRuntimeModule {
    JsRuntimeModule::new(
        runtime,
        root,
        Arc::new(VersionCache::new(root.into())),
        Arc::default(),
        std::sync::Arc::new(|| Ok(false)),
    )
    .unwrap()
}
#[test]
fn providers_keep_separate_catalogs_and_share_only_project_operations() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let bun = module(&root, Runtime::Bun);
    let deno = module(&root, Runtime::Deno);
    assert!(bun.package_catalog().is_none());
    let catalog = deno.package_catalog().unwrap();
    assert_eq!(catalog.package, "deno");
    assert!(
        catalog.brew_lookup == flyenv_module_api::package_catalog::BrewLookup::ExactSearch
            && !catalog.supports(PackageSource::Port)
    );
    for m in [&bun, &deno] {
        assert!(m.service().is_none());
        assert!(m.config().is_some() && m.logs().is_some());
        let names: Vec<_> = m.operations().iter().map(|o| o.name).collect();
        assert!(
            names.contains(&"projectStart")
                && names.contains(&"projectFiles")
                && names.contains(&"groupProjects")
        );
        assert!(
            names
                .iter()
                .all(|n| !n.starts_with("gvm") && !n.starts_with("package"))
        );
    }
}
fn fixture(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        path,
        format!(
            r#"#!/bin/sh
[ "$1" = --version ] && [ "$PWD" = "${{0%/*}}" ] || exit 4
echo probe >> "$0.calls"
echo '{text}' >&2
"#
        ),
    )
    .unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}
#[test]
fn both_caches_keep_duplicates_retry_failures_and_invalidate_replaced_bins() {
    let child = env::var_os("FLYENV_JS_PROBE_FIXTURE");
    let tmp = tempfile::tempdir().unwrap();
    let root = child
        .clone()
        .map(PathBuf::from)
        .unwrap_or_else(|| tmp.path().canonicalize().unwrap());
    let dirs = ["x", "y", "z"].map(|d| root.join(d));
    for r in [Runtime::Bun, Runtime::Deno] {
        let bins = dirs.clone().map(|d| d.join("bin").join(r.id()));
        if child.is_none() {
            let (ok, bad) = match r {
                Runtime::Bun => ("bun-v1.9.2+platform", "invalid"),
                Runtime::Deno => (
                    "deno 1.9.2 (stable)\nv8 12.2.3\ntypescript 5.6.4",
                    "v8 12.2.3\ntypescript 5.6.4",
                ),
            };
            for p in &bins[..2] {
                fixture(p, ok);
            }
            fixture(&bins[2], bad);
        }
        let m = module(&root, r);
        let report = m.scan_report_in_batch(&dirs, &Default::default()).unwrap();
        assert_eq!(
            report
                .items
                .iter()
                .filter(|i| bins.contains(&i.bin) && i.version == "1.9.2")
                .count(),
            2
        );
        assert!(report.issues.iter().any(|i| i.bin == bins[2]));
        assert!(
            m.save_preferences(VersionPreferences {
                selected: bins[2].display().to_string(),
                ..Default::default()
            })
            .is_err()
        );
    }
    if child.is_some() {
        return;
    }
    assert!(
        Command::new(env::current_exe().unwrap())
            .env("FLYENV_JS_PROBE_FIXTURE", &root)
            .args([
                "--exact",
                "both_caches_keep_duplicates_retry_failures_and_invalidate_replaced_bins"
            ])
            .status()
            .unwrap()
            .success()
    );
    for r in [Runtime::Bun, Runtime::Deno] {
        let bins = dirs.clone().map(|d| d.join("bin").join(r.id()));
        for (i, p) in bins.iter().enumerate() {
            assert_eq!(
                fs::read_to_string(p.with_extension("calls"))
                    .unwrap()
                    .lines()
                    .count(),
                if i == 2 { 2 } else { 1 }
            );
        }
        fixture(
            &bins[1],
            match r {
                Runtime::Bun => "1.10.0",
                Runtime::Deno => "deno 1.10.0 (stable)",
            },
        );
        let rows = module(&root, r).scan(&dirs).unwrap();
        assert_eq!(
            rows.iter().find(|i| bins.contains(&i.bin)).unwrap().bin,
            bins[1]
        );
    }
}

use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    time::{Duration, Instant},
};
fn invoke(m: &JsRuntimeModule, name: &str, args: Value) -> flyenv_shared::Result<Value> {
    let operations = m.operations();
    let operation = operations.iter().find(|o| o.name == name).unwrap();
    Ok(serde_json::from_str(&operation.invoke(&args.to_string())?).unwrap())
}
fn request(port: u16) -> Option<String> {
    let timeout = Duration::from_millis(500);
    let mut stream = TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), timeout).ok()?;
    stream.set_read_timeout(Some(timeout)).unwrap();
    stream
        .write_all(b"GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
        .unwrap();
    let mut text = String::new();
    stream.take(4096).read_to_string(&mut text).ok()?;
    Some(text.split_once("\r\n\r\n")?.1.to_owned())
}
fn wait_for(port: u16, version: &str) {
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        if let Some(body) = request(port) {
            assert_eq!(body, version);
            return;
        }
        assert!(Instant::now() < deadline, "No project response on {port}");
        std::thread::sleep(Duration::from_millis(35));
    }
}
fn project(path: &Path, bin: &Path, runtime: Runtime, port: u16) -> Value {
    let command = match runtime {
        Runtime::Bun => "bun run server.js".into(),
        Runtime::Deno => format!(
            "deno run --no-config --no-prompt --cached-only --allow-env=TEST_LABEL --allow-net=127.0.0.1:{port} server.js"
        ),
    };
    json!({
    "id":"","path":path,"comment":"demo","binBin":bin,"binVersion":"untrusted","binPath":"untrusted",
    "isService":true,"commandType":"command","runCommand":command,"runFile":"",
    "projectPort":port,"additionalProjectPorts":[],
    "configPath":[{"name":"Project file","path":"settings.txt"}],
    "logPath":[{"name":"Test log","path":"custom.log"}],
    "pidPath":"","isSudo":false,
    "envVarType":if runtime==Runtime::Bun{"specify"}else{"file"},"envVar":"export TEST_LABEL='bun-ok'","envFile":"project.env","runInTerminal":false
    })
}
#[test]
#[ignore = "Isolated macOS Bun and Deno copies, set FLYENV_JS_TEST_ROOT"]
fn bound_projects_switch_versions_preserve_files_and_release_processes() {
    let source = PathBuf::from(env::var_os("FLYENV_JS_TEST_ROOT").unwrap());
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    for runtime in [Runtime::Bun, Runtime::Deno] {
        let name = runtime.id();
        let versions = match runtime {
            Runtime::Bun => ["1.1.45", "1.3.14"],
            Runtime::Deno => ["2.4.5", "2.9.9"],
        };
        let dirs = versions.map(|v| root.join(format!("{name} tool {v}")));
        let bins = dirs.clone().map(|dir| dir.join(name));
        for (version, dir) in versions.iter().zip(&dirs) {
            fs::create_dir(dir).unwrap();
            fs::copy(source.join(name).join(version).join(name), dir.join(name)).unwrap();
        }
        let path = root.join(format!("{name} project 'private'"));
        fs::create_dir(&path).unwrap();
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let code = match runtime {
            Runtime::Bun => {
                r#"console.log("out:"+process.env.TEST_LABEL);console.error("err:"+Bun.version);
Bun.serve({hostname:"127.0.0.1",port:PORT,fetch:()=>new Response(Bun.version)});"#
            }
            Runtime::Deno => {
                r#"console.log("out:"+Deno.env.get("TEST_LABEL"));console.error("err:"+Deno.version.deno);
Deno.serve({hostname:"127.0.0.1",port:PORT},()=>new Response(Deno.version.deno));"#
            }
        };
        fs::write(
            path.join("server.js"),
            code.replace("PORT", &port.to_string()),
        )
        .unwrap();
        fs::write(path.join("settings.txt"), "test").unwrap();
        fs::write(path.join("custom.log"), "custom").unwrap();
        fs::write(path.join("project.env"), "export TEST_LABEL=deno-ok").unwrap();
        let m = module(&root.join("app-data"), runtime);
        let rows = m.scan(&dirs).unwrap();
        assert_eq!(
            rows.iter()
                .filter(|r| bins.contains(&r.bin))
                .map(|r| r.version.as_str())
                .collect::<Vec<_>>(),
            [versions[1], versions[0]]
        );
        m.save_preferences(VersionPreferences {
            dirs: dirs.to_vec(),
            selected: bins[1].display().to_string(),
            ..Default::default()
        })
        .unwrap();
        let projects = invoke(&m, "projects", json!({})).unwrap();
        assert_eq!(projects["items"], json!([]));
        let mut entry = project(&path, &bins[0], runtime, port);
        entry["additionalProjectPorts"] = json!([port]);
        assert_eq!(
            invoke(
                &m,
                "saveProject",
                json!({"project":entry,"revision":projects["revision"]})
            )
            .unwrap_err()
            .code,
            "argument"
        );
        entry["additionalProjectPorts"] = json!([]);
        let saved = invoke(
            &m,
            "saveProject",
            json!({"project":entry,"revision":projects["revision"]}),
        )
        .unwrap();
        let p = &saved["items"][0];
        let id = &p["id"];
        assert_eq!(p["binVersion"], versions[0]);
        assert_eq!(p["binBin"], json!(bins[0]));
        assert_eq!(
            invoke(&m, "groupProjects", json!({})).unwrap()[0]["path"],
            json!(path)
        );
        assert_eq!(
            invoke(&m, "projectStart", json!({"id":id,"expectedPath":root}))
                .unwrap_err()
                .code,
            "superseded"
        );
        let target = json!({"id":id});
        drop(listener);
        let first = invoke(&m, "projectStart", target.clone()).unwrap();
        wait_for(port, versions[0]);
        assert_eq!(
            first["pid"],
            invoke(&m, "projectStart", target.clone()).unwrap()["pid"]
        );
        let files = invoke(&m, "projectFiles", target.clone()).unwrap();
        let conf = m.config().unwrap();
        let doc = conf
            .read_target(files["configs"][0]["key"].as_str().unwrap())
            .unwrap();
        assert_eq!(doc.text, "test");
        conf.save("updated", &doc.revision).unwrap();
        assert_eq!(
            fs::read_to_string(path.join("settings.txt")).unwrap(),
            "updated"
        );
        let log = |i: usize| {
            m.logs()
                .unwrap()
                .read_log(files["logs"][i]["key"].as_str().unwrap(), None)
                .unwrap()
                .text
        };
        assert!(log(0).contains(&format!("out:{name}-ok")));
        assert!(log(1).contains(&format!("err:{}", versions[0])));
        assert_eq!(log(2), "custom");
        let mut changed = p.clone();
        changed["binBin"] = json!(bins[1]);
        let updated = invoke(
            &m,
            "saveProject",
            json!({"project":changed,"revision":saved["revision"]}),
        )
        .unwrap();
        wait_for(port, versions[1]);
        let second = invoke(&m, "projectStatuses", json!({})).unwrap()[0].clone();
        assert_ne!(first["pid"], second["pid"]);
        assert_eq!(
            invoke(
                &m,
                "removeProject",
                json!({"id":id,"revision":saved["revision"]})
            )
            .unwrap_err()
            .code,
            "conflict"
        );
        assert_eq!(
            invoke(&m, "projectStop", target.clone()).unwrap()["state"],
            "stopped"
        );
        assert!(request(port).is_none());
        drop(m);
        let m = module(&root.join("app-data"), runtime);
        let reopened = invoke(&m, "projectStart", target.clone()).unwrap();
        wait_for(port, versions[1]);
        eprintln!(
            "{name} HTTP {port} {} PID {} -> {} PID {}, reopened {}",
            versions[0], first["pid"], versions[1], second["pid"], reopened["pid"]
        );
        m.shutdown().unwrap();
        assert!(request(port).is_none());
        fs::rename(&bins[1], root.join(format!("{name}-moved"))).unwrap();
        let rows = m.scan(&dirs).unwrap();
        assert_eq!(
            rows.iter().find(|r| bins.contains(&r.bin)).unwrap().bin,
            bins[0]
        );
        assert!(invoke(&m, "projectStart", target.clone()).is_err());
        assert!(request(port).is_none());
        // A manager can replace the executable in place. Notes must not silently
        // accept the new version, but an explicit re-selection should repair it.
        fs::copy(&bins[0], &bins[1]).unwrap();
        m.scan(&dirs).unwrap();
        assert!(invoke(&m, "projectStart", target.clone()).is_err());
        let mut edited = updated["items"][0].clone();
        edited["comment"] = json!("preserve binding");
        let noted = invoke(
            &m,
            "saveProject",
            json!({"project":edited,"revision":updated["revision"]}),
        )
        .unwrap();
        assert_eq!(noted["items"][0]["binVersion"], versions[1]);
        assert!(invoke(&m, "projectStart", target.clone()).is_err());
        edited["binVersion"] = json!(versions[0]);
        let updated = invoke(
            &m,
            "saveProject",
            json!({"project":edited,"revision":noted["revision"]}),
        )
        .unwrap();
        assert_eq!(updated["items"][0]["binVersion"], versions[0]);
        assert_eq!(updated["items"][0]["binBin"], json!(bins[1]));
        let repaired = invoke(&m, "projectStart", target.clone()).unwrap();
        wait_for(port, versions[0]);
        eprintln!("{name} same-path rebind {}", repaired["pid"]);
        invoke(&m, "projectStop", target.clone()).unwrap();
        fs::remove_file(&bins[1]).unwrap();
        m.scan(&dirs).unwrap();
        let mut fallback = updated["items"][0].clone();
        fallback["binBin"] = json!(bins[0]);
        let restored = invoke(
            &m,
            "saveProject",
            json!({"project":fallback,"revision":updated["revision"]}),
        )
        .unwrap();
        let last = invoke(&m, "projectStart", target.clone()).unwrap();
        wait_for(port, versions[0]);
        eprintln!("{name} rebound {}", last["pid"]);
        // System mode follows this project's PATH without changing global shell files.
        let mut system = restored["items"][0].clone();
        system["binBin"] = json!("");
        system["envVarType"] = json!("specify");
        system["envVar"] = json!(format!(
            "export PATH='{}:/usr/bin:/bin'\nTEST_LABEL=system",
            dirs[1].display()
        ));
        fs::rename(root.join(format!("{name}-moved")), &bins[1]).unwrap();
        let latest = invoke(
            &m,
            "saveProject",
            json!({"project":system,"revision":restored["revision"]}),
        )
        .unwrap();
        assert_eq!(latest["items"][0]["binVersion"], "");
        assert_eq!(latest["items"][0]["binPath"], "");
        wait_for(port, versions[1]);
        assert!(
            m.logs()
                .unwrap()
                .read_log(files["logs"][0]["key"].as_str().unwrap(), None)
                .unwrap()
                .text
                .contains("out:system")
        );
        eprintln!("{name} system PATH {}", versions[1]);
        invoke(
            &m,
            "removeProject",
            json!({"id":id,"revision":latest["revision"]}),
        )
        .unwrap();
        assert!(request(port).is_none());
        assert_eq!(
            invoke(&m, "projects", json!({})).unwrap()["items"],
            json!([])
        );
        assert_eq!(
            fs::read_to_string(path.join("settings.txt")).unwrap(),
            "updated"
        );
    }
}

#[test]
fn project_limits_and_service_candidates_are_module_local() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let app = root.join("app-data");
    let bun = module(&app, Runtime::Bun);
    let deno = module(&app, Runtime::Deno);
    for (i, m) in [&bun, &deno].into_iter().enumerate() {
        let runtime = if i == 0 { Runtime::Bun } else { Runtime::Deno };
        let mut list = invoke(m, "projects", json!({})).unwrap();
        assert_eq!(list["items"], json!([]));
        for n in 0..4 {
            let path = root.join(format!("{}-project-{n}", runtime.id()));
            fs::create_dir(&path).unwrap();
            let mut entry = project(&path, Path::new(""), runtime, 3000);
            if n != 0 {
                entry["isService"] = json!(false);
                entry["runCommand"] = json!("");
            }
            let result = invoke(
                m,
                "saveProject",
                json!({"revision":list["revision"],"project":entry}),
            );
            if n == 3 {
                assert_eq!(result.unwrap_err().code, "license");
                break;
            }
            list = result.unwrap();
        }
        assert_eq!(list["items"].as_array().unwrap().len(), 3);
        let candidates = invoke(m, "groupProjects", json!({})).unwrap();
        assert_eq!(candidates.as_array().unwrap().len(), 1);
        assert_eq!(candidates[0]["id"], list["items"][2]["id"]);
        assert!(invoke(m, "projectStart", json!({"id":list["items"][0]["id"]})).is_err());
    }
}
