//! A sidebar group can start before its language page has loaded the installed versions.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{fs, os::unix::fs::PermissionsExt, sync::Barrier, thread, time::Duration};

fn call(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(&app.request(route, &args.to_string()).unwrap()).unwrap()
}

#[test]
fn cold_group_start_and_service_refresh_keep_both_bindings() {
    for (module, executable, marker) in [
        ("ruby", "ruby", "ruby "),
        ("perl", "perl", "v"),
        ("erlang", "erl", "Erlang emulator version "),
        ("zig", "zig", ""),
        ("dotnet", "dotnet", ""),
        ("rust", "rustc", "rustc "),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let home = root.join("data");
        let dirs = [root.join("one"), root.join("two")];
        let request = json!({"mode":"refresh","targets":[{"module":module,"dirs":dirs}]});
        let app = AppContext::open(home.clone()).unwrap();
        for (i, path) in dirs.iter().enumerate() {
            fs::create_dir_all(path).unwrap();
            let exe = path.join(executable);
            fs::write(&exe,format!("#!/bin/sh\nif [ $# = 1 ]; then sleep .2; echo '{marker}7.{i}.0'; exit; fi\necho {i} > ran; exec /bin/sleep 20\n")).unwrap();
            fs::set_permissions(exe, fs::Permissions::from_mode(0o700)).unwrap();
        }
        call(&app, "application.installed", request.clone());
        call(
            &app,
            &format!("{module}Preferences.save"),
            json!({"selected":"","dirs":dirs,"notes":{}}),
        );
        let mut list = call(&app, &format!("{module}.ext.projects"), json!({}));
        for (i, path) in dirs.iter().enumerate() {
            let row = json!({"id":"","comment":"cold","path":path,"binBin":path.join(executable),"binVersion":"","binPath":"",
                "isService":true,"commandType":"command","runCommand":format!("exec {executable}"),"runFile":"",
                "projectPort":3210+i,"additionalProjectPorts":[],"configPath":[],"logPath":[],
                "pidPath":"","isSudo":false,"envVarType":"none","envVar":"","envFile":"","runInTerminal":false});
            list = call(
                &app,
                &format!("{module}.ext.saveProject"),
                json!({"revision":list["revision"],"project":row}),
            );
        }
        app.shutdown().unwrap();
        drop(app);
        let app = AppContext::open(home).unwrap();
        // Invalidate the persisted fingerprints without changing either reported version.
        for path in &dirs {
            let exe = path.join(executable);
            fs::write(&exe, fs::read_to_string(&exe).unwrap() + "\n").unwrap();
        }
        let barrier = &Barrier::new(3);
        let app = &app;
        thread::scope(|scope| {
            for row in list["items"].as_array().unwrap() {
                scope.spawn(move || {
                    barrier.wait();
                    let started = call(
                        app,
                        &format!("{module}.ext.projectStart"),
                        json!({"id":row["id"]}),
                    );
                    assert_eq!(started["state"], "running", "{started}");
                });
            }
            barrier.wait();
            thread::sleep(Duration::from_millis(60));
            let refreshed = call(app, "application.installed", request);
            assert!(refreshed[0]["error"].is_null(), "{refreshed}");
        });
        for (i, path) in dirs.iter().enumerate() {
            let marker = path.join("ran");
            for _ in 0..100 {
                if marker.exists() {
                    break;
                }
                thread::sleep(Duration::from_millis(20));
            }
            assert_eq!(fs::read_to_string(marker).unwrap().trim(), i.to_string());
        }
        for row in list["items"].as_array().unwrap() {
            call(
                app,
                &format!("{module}.ext.projectStop"),
                json!({"id":row["id"]}),
            );
        }
        app.shutdown().unwrap();
    }
}
