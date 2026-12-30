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
        ("bun", "bun", ""),
        ("deno", "deno", "deno "),
        ("node", "node", "v"),
        ("python", "python", "Python "),
        ("java", "java", "openjdk version \""),
        ("golang", "go", "go version go"),
        ("ruby", "ruby", "ruby "),
        ("perl", "perl", "v"),
        ("erlang", "erl", "Erlang emulator version "),
        ("zig", "zig", ""),
        ("dotnet", "dotnet", ""),
        ("rust", "rustc", "rustc "),
    ] {
        eprintln!("cold start: {module}");
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let home = root.join("data");
        let dirs = [root.join("one"), root.join("two")];
        let request = json!({"mode":"refresh","targets":[{"module":module,"dirs":dirs}]});
        let app = AppContext::open(home.clone()).unwrap();
        let bins = dirs
            .each_ref()
            .map(|path| path.join("bin").join(executable));
        let suffix = match module {
            "java" => "\"",
            "golang" => " darwin/arm64",
            _ => "",
        };
        for (i, path) in dirs.iter().enumerate() {
            fs::create_dir_all(path.join("bin")).unwrap();
            let exe = &bins[i];
            fs::write(exe,format!("#!/bin/sh\nif [ $# = 1 ]; then /bin/sleep .2; echo '{marker}7.{i}.0{suffix}'; exit; fi\necho {i} > ran; exec /bin/sleep 20\n")).unwrap();
            fs::set_permissions(exe, fs::Permissions::from_mode(0o700)).unwrap();
            if module == "golang" {
                fs::copy(exe, path.join("bin/gofmt")).unwrap();
            }
        }
        call(&app, "application.installed", request.clone());
        call(
            &app,
            &format!("{module}Preferences.save"),
            json!({"selected":"","dirs":dirs,"notes":{}}),
        );
        let mut list = call(&app, &format!("{module}.ext.projects"), json!({}));
        for (i, path) in dirs.iter().enumerate() {
            let row = json!({"id":"","comment":"cold","path":path,"binBin":bins[i],"binVersion":"","binPath":"",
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
        for exe in &bins {
            fs::write(exe, fs::read_to_string(exe).unwrap() + "\n").unwrap();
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

#[test]
fn only_an_interactive_group_gets_permission_to_request_a_project_terminal() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let app = AppContext::open(root.join("data")).unwrap();
    for module in [
        "bun",
        "deno",
        "node",
        "java",
        "python",
        "golang",
        "ruby",
        "perl",
        "erlang",
        "zig",
        "dotnet",
        "rust",
        "flutter",
        "roadrunner",
        "swoole-cli",
    ] {
        let path = root.join(module);
        fs::create_dir(&path).unwrap();
        let action = |verb: &str| format!("{module}.ext.{verb}");
        let list = call(&app, &action("projects"), json!({}));
        let row = json!({"id":"","comment":"explicit","path":path,"binBin":"","binVersion":"","binPath":"",
            "isService":true,"commandType":"command","runCommand":"touch launched","runFile":"",
            "projectPort":3210,"additionalProjectPorts":[],"configPath":[],"logPath":[],
            "pidPath":"","isSudo":true,"envVarType":"none","envVar":"","envFile":"","runInTerminal":false,
            "projectType":"custom"});
        let saved = call(
            &app,
            &action("saveProject"),
            json!({"revision":list["revision"],"project":row}),
        );
        let list = call(&app, &action("groupProjects"), json!({}));
        assert!(list[0]["terminalRevision"].is_null(), "{module} {list}");
        let list = call(
            &app,
            &action("groupProjects"),
            json!({"includeTerminalRevision":true}),
        );
        assert_eq!(
            list[0]["terminalRevision"], saved["revision"],
            "{module} {list}"
        );
        let args = json!({"id":list[0]["id"]});
        assert!(
            app.request(&action("projectStart"), &args.to_string())
                .is_err(),
            "{module}"
        );
        assert!(!path.join("launched").exists());
        let stale = json!({"id":list[0]["id"],"revision":"stale"});
        assert!(
            app.request(&action("projectTerminal"), &stale.to_string())
                .is_err(),
            "{module}"
        );
    }
}

#[test]
fn preset_full_edit_does_not_validate_or_replace_hidden_port_data() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let home = root.join("data");
    let app = AppContext::open(home.clone()).unwrap();
    for module in ["swoole-cli", "roadrunner", "ruby"] {
        let work = root.join(module);
        fs::create_dir(&work).unwrap();
        let action = |verb: &str| format!("{module}.ext.{verb}");
        let empty = call(&app, &action("projects"), json!({}));
        let item = json!({"id":"","path":work,"comment":"preset","binVersion":"","binBin":"","binPath":"",
            "isService":true,"runCommand":"sleep 10","runFile":"","commandType":"command","projectPort":3456,
            "additionalProjectPorts":[],"configPath":[],"logPath":[],"pidPath":"",
            "envVarType":"none","envVar":"","envFile":"","runInTerminal":false,"isSudo":false,
            "launchPreset":"custom","launchManaged":false,"launchScript":""});
        call(
            &app,
            &action("saveProject"),
            json!({"project":item,"revision":empty["revision"],"fullEdit":true}),
        );
        let document = home.join(module).join("projects.json");
        let read = || serde_json::from_slice::<Value>(&fs::read(&document).unwrap()).unwrap();
        for old in [
            json!([8081, 8082]),
            json!(["old", 8081]),
            json!({"future":"unknown"}),
        ] {
            let mut rows = read();
            rows[0]["additionalProjectPorts"] = old.clone();
            fs::write(&document, rows.to_string()).unwrap();
            let list = call(&app, &action("projects"), json!({}));
            let mut row = list["items"][0].clone();
            row["comment"] = json!("revised");
            let mut req = json!({"revision":list["revision"],"project":row,"fullEdit":true});
            if module == "ruby" && old != json!([8081, 8082]) {
                assert!(
                    app.request(&action("saveProject"), &req.to_string())
                        .is_err()
                );
                continue;
            }
            if module != "ruby" {
                req["project"]["additionalProjectPorts"] = json!([]);
            }
            call(&app, &action("saveProject"), req);
            assert_eq!(read()[0]["additionalProjectPorts"], old, "{module}");
        }
        // An unchanged runtime still regenerates preset environments on quick save.
        let mut rows = read();
        rows[0]["additionalProjectPorts"] = json!([]);
        fs::write(&document, rows.to_string()).unwrap();
        let list = call(&app, &action("projects"), json!({}));
        let mut row = list["items"][0].clone();
        row["comment"] = json!("quick");
        let environment = work.join(".flyenv");
        assert!(environment.is_file(), "{module}");
        fs::remove_file(&environment).unwrap();
        call(
            &app,
            &action("saveProject"),
            json!({"revision":list["revision"],"project":row}),
        );
        assert_eq!(environment.exists(), module != "ruby", "{module}");
    }
}

#[test]
fn bound_flutter_projects_resolve_dart_separately_from_flutter() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let sdk = root.join("Selected SDK");
    let bin = sdk.join("bin");
    fs::create_dir_all(&bin).unwrap();
    // Probe the normal launcher, then record the exact target and argv of a project command.
    for name in ["flutter", "dart"] {
        let path = bin.join(name);
        fs::write(
            &path,
            format!(
                r#"#!/bin/sh
if [ "$1" = "--version" ]; then
  echo "Flutter 3.42.0 • channel stable"
  exit
fi
printf '%s\n' '{name}' "$@" >> receipt
exec /bin/sleep 20
"#
            ),
        )
        .unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let app = AppContext::open(root.join("app")).unwrap();
    let scan = json!({"mode":"refresh","targets":[{"module":"flutter", "dirs":[sdk]}]});
    call(&app, "application.installed", scan);
    let mut list = call(&app, "flutter.ext.projects", json!({}));
    for (index, command) in ["dart", "flutter"].iter().enumerate() {
        let project = root.join(format!("{command} workspace"));
        fs::create_dir(&project).unwrap();
        let row = json!({
            "id":"","comment":command,"path":project,"binBin":bin.join("flutter"),
            "binVersion":"","binPath":"","isService":true,"commandType":"command",
            "runCommand":format!("exec {command} 'local service.dart' --check"),"runFile":"",
            "projectPort":3400+index,"additionalProjectPorts":[],"configPath":[],"logPath":[],
            "pidPath":"","isSudo":false,"envVarType":"none","envVar":"","envFile":"","runInTerminal":false
        });
        list = call(
            &app,
            "flutter.ext.saveProject",
            json!({"revision":list["revision"],"project":row}),
        );
        let id = json!({"id":list["items"][0]["id"]});
        let state = call(&app, "flutter.ext.projectStart", id.clone());
        assert_eq!(state["state"], "running", "{state}");
        let receipt = project.join("receipt");
        for _ in 0..100 {
            if fs::read_to_string(&receipt).is_ok_and(|s| s.ends_with("--check\n")) {
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }
        call(&app, "flutter.ext.projectStop", id);
        assert_eq!(
            fs::read_to_string(receipt).unwrap(),
            format!("{command}\nlocal service.dart\n--check\n")
        );
    }
    app.shutdown().unwrap();
}
