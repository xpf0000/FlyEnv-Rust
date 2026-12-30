use flyenv_application::AppContext;
use flyenv_module_api::module::SoftwareModule;
use serde_json::{Value, json};
use std::path::Path;

#[path = "../fixtures/project_opener.rs"]
mod project_opener;

pub(super) fn samples(app: &AppContext, root: &Path, module: &str) -> Value {
    let call = |op: &str, args: Value| -> Value {
        serde_json::from_str(
            &app.request(&format!("{module}.ext.{op}"), &args.to_string())
                .unwrap(),
        )
        .unwrap()
    };
    let empty = call("projects", json!({}));
    let mut save = json!({"revision":empty["revision"],"fullEdit":true,"shellDirectory":root.canonicalize().unwrap(),"project":{
        "id":"","comment":"wire fixture","path":root,"binBin":"","binVersion":"","binPath":"",
        "isService":true,"commandType":"command","runCommand":"exec /bin/sleep 20","runFile":"",
        "projectPort":3000,"additionalProjectPorts":[3010],"configPath":[{"name":"Package","path":"package.json"}],
        "logPath":[],"pidPath":"","isSudo":false,"envVarType":"none","envVar":"","envFile":"","runInTerminal":false
    }});
    if module == "swoole-cli" {
        save["project"]["launchPreset"] = json!("custom");
        save["project"]["launchScript"] = json!("server.php");
    }
    if module == "roadrunner" {
        save["project"]["launchPreset"] = json!("custom");
        save["project"]["launchManaged"] = json!(false);
        save["project"]["launchPhpBin"] = json!("");
        save["project"]["launchPhpVersion"] = json!("");
    }
    let saved = call("saveProject", save.clone());
    assert!(!saved["items"][0]["id"].as_str().unwrap().is_empty());
    let registered = json!({"id":saved["items"][0]["id"],"revision":saved["revision"]});
    let id = json!({"id":saved["items"][0]["id"]});
    let movement = json!({"revision":saved["revision"],"id":id["id"],"index":0});
    let ordered = call("moveProject", movement.clone());
    // The fixture is the application data root. A new registration may not
    // write .flyenv there. Later snapshots must not repeat a transient warning.
    assert!(saved["environmentError"].is_string());
    assert!(!root.join(".flyenv").exists());
    let mut snapshot = saved.clone();
    snapshot.as_object_mut().unwrap().remove("environmentError");
    assert_eq!(ordered, snapshot);
    let open = json!({"revision":saved["revision"],"id":id["id"],"target":"Finder"});
    let mut invalid = open.clone();
    invalid["path"] = json!(root);
    assert!(
        app.request(&format!("{module}.ext.openProject"), &invalid.to_string())
            .is_err()
    );
    // Replay the same registration through the native command recorder without launching Finder.
    let home = tempfile::tempdir().unwrap();
    let expected = root.canonicalize().unwrap();
    let recorder = project_opener::app(home.path(), None, move |cmd| {
        if cmd.get_program() == "/usr/bin/osascript" {
            assert_eq!(cmd.get_args().len(), 1);
            assert!(Path::new(cmd.get_args().next().unwrap()).is_file());
        } else {
            assert_eq!(cmd.get_program(), "/usr/bin/open");
            assert_eq!(cmd.get_args().last(), Some(expected.as_os_str()));
        }
        Ok(())
    });
    std::fs::write(
        home.path().join("fixture/projects.json"),
        serde_json::to_string_pretty(&saved["items"]).unwrap(),
    )
    .unwrap();
    let opened: Value = serde_json::from_str(
        &recorder
            .request("fixture.ext.openProject", &open.to_string())
            .unwrap(),
    )
    .unwrap();
    let terminal: Value = serde_json::from_str(
        &recorder
            .request("fixture.ext.projectTerminal", &registered.to_string())
            .unwrap(),
    )
    .unwrap();
    assert_eq!(terminal, true);
    // Feed the bridge both malformed container and malformed element cases.
    // Only the private recorder is seeded with legacy data.
    let mut mixed = saved["items"][0].clone();
    mixed["projectPort"] = json!("3000");
    mixed["additionalProjectPorts"] = json!([4000, "5000"]);
    let mut malformed = mixed.clone();
    malformed["id"] = json!("malformed");
    malformed["additionalProjectPorts"] = Value::Null;
    std::fs::write(
        home.path().join("fixture/projects.json"),
        json!([mixed, malformed]).to_string(),
    )
    .unwrap();
    let legacy: Value =
        serde_json::from_str(&recorder.request("fixture.ext.projects", "{}").unwrap()).unwrap();
    assert_eq!(
        legacy["portInputs"][0]["additional"],
        json!(["4000", "\"5000\""])
    );
    assert_eq!(legacy["portInputs"][1]["additional"], Value::Null);
    let documents = call("projectFiles", id.clone());
    let members = call("groupProjects", json!({}));
    let package = (module == "node").then(|| call("package", id.clone()));
    #[cfg(unix)]
    let started = call("projectStart", id.clone());
    #[cfg(not(unix))]
    let started = call("projectStop", id.clone());
    let statuses = call("projectStatuses", json!({}));
    let stopped = call("projectStop", id.clone());
    let removed = call("removeProject", registered.clone());
    assert_eq!(removed["items"], json!([]));
    let mut operations = json!({
        "groupProjects":{"args":{},"result":members},
        "projectFiles":{"args":id,"result":documents},
        "projectTerminal":{"args":registered,"result":terminal},
        "projectStart":{"args":id,"result":started},
        "projectStop":{"args":id,"result":stopped},
        "projectStatuses":{"args":{},"result":statuses},
        "projects":{"args":{},"result":legacy},
        "saveProject":{"args":save,"result":saved},
        "moveProject":{"args":movement,"result":ordered},
        "openProject":{"args":open,"result":opened},
        "removeProject":{"args":registered,"result":removed}
    });
    // The PHP provider also exports FPM operations. Its wire test compares
    // the combined sample keys against the complete operation list.
    if module == "php" {
        return operations;
    }
    let other = tempfile::tempdir().unwrap();
    let cache = std::sync::Arc::new(flyenv_platform::version_cache::VersionCache::new(
        other.path().into(),
    ));
    let inactive: flyenv_core::language_projects::ProjectEntitlement =
        std::sync::Arc::new(|| Ok(false));
    let provider: Box<dyn SoftwareModule> = if let Some(package) = package {
        let (args, opened) = script_sample(app, root, save["project"].clone());
        operations["runScript"] = json!({"args":args,"result":opened});
        operations["package"] = json!({"args":id,"result":package});
        #[cfg(target_os = "macos")]
        {
            for method in ["localVersions", "currentNodeTool"] {
                operations[method] = json!({"args":{},"result":call(method,json!({}))});
            }
            let check = json!({"id":id["id"],"session":3,"revision":package["revision"]});
            let change = json!({"name":"example","isDev":false,"latest":"^1.0.1"});
            let update = json!({"id":id["id"],"session":3,"revision":package["revision"],"confirmed":false,"changes":[change]});
            let release = json!({"id":id["id"],"session":3});
            for (method, args) in [("packageJsonUpdate", &check), ("savePackage", &update)] {
                assert!(
                    app.request(&format!("node.ext.{method}"), &args.to_string())
                        .is_err()
                );
            }
            operations["packageJsonUpdate"] = json!({"args":check,"result":[change]});
            operations["savePackage"] =
                json!({"args":update,"result":{"package":package,"remaining":[]}});
            operations["releasePackage"] =
                json!({"args":release,"result":call("releasePackage",release.clone())});
            let query = json!({"version":"24.14.0","cancel":false});
            assert!(
                app.request("node.ext.versionProgress", &query.to_string())
                    .is_err()
            );
            operations["versionProgress"] = json!({"args":query,"result":{"state":"installing","percent":100,"error":null,"warning":null}});
            let open = json!({"tool":"fnm","action":"install","source":"shell","version":"24.14.0","confirmed":false,"deactivateLibuuid":false,"cols":80,"rows":24,"resumeOnly":false});
            assert!(
                app.request("node.ext.managerOpen", &open.to_string())
                    .is_err()
            );
            assert!(
                app.request("node.ext.managerStatus", r#"{"tool":"unknown"}"#)
                    .is_err()
            );
            operations["managerOpen"] = json!({"args":open,"result":flyenv_terminal::Opened{id:6,pid:Some(33),resumed:false}});
            operations["managerStatus"] = json!({"args":{"tool":"fnm"},"result":{"installed":false,"version":"","current":"","versions":[],"brew":true,"port":false}});
        }
        Box::new(
            flyenv_node::NodeModule::with_discovery(
                other.path(),
                cache,
                Default::default(),
                Default::default(),
                inactive,
            )
            .unwrap(),
        )
    } else if module == "golang" {
        #[cfg(unix)]
        {
            let empty = json!({});
            let names = vec!["go1.26.5".to_owned()];
            let selection = json!({"name":"go1.26.5"});
            let open = json!({"name":"go1.26.5","action":"install","confirmed":false,"rows":24,"cols":80,"resumeOnly":false});
            assert!(
                app.request("golang.ext.gvmOpen", &open.to_string())
                    .is_err()
            );
            // The user's GVM init script must never execute during a wire check.
            // The isolated AppKit and module tests exercise the real command parser.
            operations["gvmCatalog"] = json!({"args":empty,"result":{"available":true,"versions":[
                {"name":"go1.26.5","version":"1.26.5","installed":true,"isDefault":true}
            ]}});
            operations["gvmStatus"] =
                json!({"args":empty,"result":call("gvmStatus", empty.clone())});
            operations["gvmReleases"] = json!({"args":empty,"result":names});
            operations["gvmSetDefault"] =
                json!({"args":selection,"result":operations["gvmStatus"]["result"]});
            operations["gvmOpen"] = json!({"args":open,"result":flyenv_terminal::Opened { id: 5, pid: Some(32), resumed: false }});
        }
        Box::new(
            flyenv_golang::GoModule::new(
                other.path(),
                cache,
                Default::default(),
                Default::default(),
                inactive,
            )
            .unwrap(),
        )
    } else {
        match module {
            #[cfg(target_os = "macos")]
            "bun" | "deno" => {
                use flyenv_js_runtime::{JsRuntimeModule, Runtime};
                let runtime = if module == "bun" {
                    Runtime::Bun
                } else {
                    Runtime::Deno
                };
                Box::new(
                    JsRuntimeModule::new(
                        runtime,
                        other.path(),
                        cache,
                        Default::default(),
                        inactive,
                    )
                    .unwrap(),
                )
            }
            #[cfg(target_os = "macos")]
            "ruby" | "perl" | "erlang" | "flutter" | "roadrunner" | "swoole-cli" | "zig"
            | "dotnet" | "rust" => {
                use flyenv_interpreters::{InterpreterModule, Runtime};
                let runtime = match module {
                    "ruby" => Runtime::Ruby,
                    "erlang" => Runtime::Erlang,
                    "flutter" => Runtime::Flutter,
                    "roadrunner" => Runtime::RoadRunner,
                    "swoole-cli" => Runtime::SwooleCli,
                    "zig" => Runtime::Zig,
                    "dotnet" => Runtime::DotNet,
                    "rust" => Runtime::Rust,
                    _ => Runtime::Perl,
                };
                Box::new(
                    InterpreterModule::new(
                        runtime,
                        other.path(),
                        cache,
                        Default::default(),
                        inactive,
                    )
                    .unwrap(),
                )
            }
            "java" => Box::new(
                flyenv_java::JavaModule::new(other.path(), cache, Default::default(), inactive)
                    .unwrap(),
            ),
            "python" => Box::new(
                flyenv_python::PythonModule::new(
                    other.path(),
                    cache,
                    Default::default(),
                    inactive,
                    #[cfg(target_os = "macos")]
                    Default::default(),
                )
                .unwrap(),
            ),
            _ => panic!("No project provider for {module} on this platform"),
        }
    };
    #[cfg(target_os = "macos")]
    if matches!(module, "node" | "python" | "golang") {
        let start = json!({"framework":"fixture","dir":root,"bin":"","version":"*","rows":24,"cols":80,"resumeOnly":false,"confirmed":false});
        let reveal = json!({"dir":root});
        for (name, args) in [("createProject", &start), ("openCreatedProject", &reveal)] {
            assert!(
                app.request(&format!("{module}.ext.{name}"), &args.to_string())
                    .is_err()
            );
        }
        operations["createProject"] =
            json!({"args":start,"result":flyenv_terminal::Opened{id:7,pid:Some(17),resumed:false}});
        operations["openCreatedProject"] = json!({"args":reveal,"result":true});
    }
    #[cfg(target_os = "macos")]
    if module == "rust" {
        let request =
            json!({"action":"bootstrap","confirmed":false,"resumeOnly":false,"rows":24,"cols":80});
        assert!(
            app.request("rust.ext.rustupOpen", &request.to_string())
                .is_err()
        );
        operations["rustupCatalog"] = json!({"args":{},"result":{"installed":true,"toolchains":[{"id":"stable-aarch64-apple-darwin","name":"stable","version":"1.100.1","isDefault":true}],"targets":[{"name":"aarch64-apple-darwin","installed":true}],"targetToolchain":"stable-aarch64-apple-darwin"}});
        operations["rustupReveal"] =
            json!({"args":{"id":"stable-aarch64-apple-darwin"},"result":true});
        operations["rustupOpen"] = json!({"args":request,"result":flyenv_terminal::Opened{id:8,pid:Some(18),resumed:false}});
    }
    if module == "swoole-cli" {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("server.php"), "").unwrap();
        std::fs::write(dir.path().join("artisan"), "").unwrap();
        let query = json!({"path":dir.path(),"script":"server.php"});
        let result = call("inspectProject", query.clone());
        assert_eq!(result["preset"], "laravel-octane");
        assert_eq!(result["files"], json!(["server.php"]));
        operations["inspectProject"] = json!({"args":query,"result":result});
    }
    if module == "roadrunner" {
        let dir = tempfile::tempdir().unwrap();
        let query = json!({"path":dir.path(),"script":""});
        let state = call("inspectProject", query.clone());
        assert_eq!(state["revision"], "missing");
        let change = json!({"path":dir.path(),"script": state["path"],"preset":"fileserver",
            "managed":true,"phpBin":"","port":38427,"revision":state["revision"]});
        let result = call("createConfig", change.clone());
        assert_eq!(result["port"], 38427);
        operations["inspectProject"] = json!({"args":query,"result":state});
        operations["createConfig"] = json!({"args":change,"result":result});
    }
    if module == "flutter" {
        // Avoid automatic SDK probing, device discovery and writes to a user profile.
        assert!(
            app.request(
                "flutter.ext.androidAutoFix",
                r#"{"confirmed":false,"action":"all"}"#
            )
            .is_err()
        );
        assert!(
            app.request("flutter.ext.openDirectory", r#"{"path":"relative"}"#)
                .is_err()
        );
        assert!(
            app.request(
                "flutter.ext.advancedAction",
                r#"{"action":"shell","arg":""}"#
            )
            .is_err()
        );
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().canonicalize().unwrap();
        std::fs::write(project.join("pubspec.yaml"), "name: fixture\n").unwrap();
        let read = json!({"projectDir":project,"checkOutdated":false,"flutterBin":""});
        let state = call("readProjectConfig", read.clone());
        operations["readProjectConfig"] = json!({"args":read,"result":state});
        let files = json!({"android":"","ios":"","web":"","windows":"","macos":"","linux":""});
        let settings = json!({"projectName":"fixture","orgName":"","dependencies":[],"packageNames":state["packageNames"],"firebaseFiles":files,"appIcons":files});
        let apply = json!({"projectDir":project,"revision":state["revision"],"flutterBin":"","settings":settings,"checkOutdated":false});
        let create = json!({"parentDir":project,"template":"app","settings":settings,"checkOutdated":false,"flutterBin":""});
        std::fs::create_dir(project.join("fixture")).unwrap();
        assert!(
            app.request("flutter.ext.createFlutterProject", &create.to_string())
                .is_err()
        );
        let reply =
            json!({"projectPath":project,"logs":[],"warnings":[],"output":"","outdated":[]});
        operations["createFlutterProject"] = json!({"args":create,"result":reply});
        operations["applyProjectConfig"] = json!({"args":apply,"result":reply});
        for (op, args) in [
            ("pubDevSearch", json!({"query":""})),
            ("pubPackageVersions", json!({"package":""})),
        ] {
            operations[op] = json!({"args":args,"result":call(op,args.clone())});
        }
        let invalid = json!({"action":"run","projectDir":""});
        operations["quickAction"] =
            json!({"args":invalid,"result":call("quickAction",invalid.clone())});
        operations["openDirectory"] = json!({"args":{"path":"/project"},"result":true});
        operations["sdkInfo"] = json!({"args":{},"result":{"ok":false,"message":"missing","flutterBin":"","source":"unknown","searchDirs":[],"flutterVersion":"","dartVersion":"","channel":"","engineRevision":"","buildDate":"","raw":""}});
        operations["doctor"] = json!({"args":{},"result":{"ok":true,"message":"","flutterBin":"/flutter","source":"path","items":[{"status":"ok","title":"Flutter","details":[]}],"summary":{"total":1,"ok":1,"warning":0,"error":0,"unknown":0},"raw":"[✓] Flutter"}});
        operations["advancedAction"] = json!({"args":{"action":"channel-list","arg":""},"result":{"ok":true,"action":"channel-list","source":"path","searchDirs":[],"cwd":"","command":"flutter channel","message":"","output":"stable"}});
        operations["androidReadiness"] = json!({"args":{},"result":{"ok":true,"message":"","env":{"ANDROID_HOME":"","ANDROID_SDK_ROOT":"","JAVA_HOME":""},"checks":[{"key":"sdk","label":"Android SDK","ok":false,"value":"Not found","hint":""}],"summary":{"total":1,"passed":0,"failed":1}}});
        operations["androidDevices"] = json!({"args":{},"result":{"ok":false,"message":"missing","adbPath":"","devices":[],"targetDevice":"","summary":{"total":0,"online":0,"offline":0,"unauthorized":0,"other":0}}});
        operations["androidDeviceAction"] = json!({"args":{"action":"info","deviceId":"fixture"},"result":{"ok":false,"action":"info","adbPath":"","targetDevice":"","message":"missing","state":"","details":""}});
        operations["androidAutoFix"] = json!({"args":{"action":"all","confirmed":true},"result":{"ok":false,"message":"missing","sdkDir":"","platformToolsDir":"","results":[]}});
    }
    let mut names = provider
        .operations()
        .into_iter()
        .map(|op| op.name)
        .collect::<Vec<_>>();
    names.sort();
    assert_eq!(
        names,
        operations
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>()
    );
    operations
}

#[cfg(unix)]
fn script_sample(app: &AppContext, root: &Path, mut project: Value) -> (Value, Value) {
    use std::{
        fs,
        os::unix::fs::PermissionsExt,
        time::{Duration, Instant},
    };
    let dir = tempfile::tempdir_in(root).unwrap();
    let path = dir.path().canonicalize().unwrap();
    for (exe, contents) in [
        ("node", "#!/bin/sh\necho v22.0.0\n"),
        (
            "npm",
            "#!/bin/sh\nprintf '[%s] ' \"$@\"\nprintf '\\n'\nexit 6\n",
        ),
    ] {
        let exe = path.join(exe);
        fs::write(&exe, contents).unwrap();
        fs::set_permissions(exe, fs::Permissions::from_mode(0o755)).unwrap();
    }
    fs::write(
        path.join("package.json"),
        r#"{"scripts":{"--wire test":"fixture"}}"#,
    )
    .unwrap();
    let call = |route, args: Value| -> Value {
        serde_json::from_str(&app.request(route, &args.to_string()).unwrap()).unwrap()
    };
    call(
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":"node","dirs":[path]}]}),
    );
    let list = call("node.ext.projects", json!({}));
    project["path"] = json!(path);
    project["binBin"] = json!(path.join("node"));
    project["isService"] = json!(false);
    let saved = call(
        "node.ext.saveProject",
        json!({"revision":list["revision"],"project":project}),
    );
    let id = &saved["items"][0]["id"];
    let mut args = json!({"id":id,"manager":"npm","script":"--wire test","expected":"fixture","cols":80,"rows":24,"resumeOnly":true});
    assert!(
        app.request("node.ext.runScript", &args.to_string())
            .unwrap_err()
            .message
            .contains("session_missing")
    );
    args["resumeOnly"] = json!(false);
    let opened = call("node.ext.runScript", args.clone());
    assert_eq!(opened["resumed"], false);
    let resuming = call("node.ext.runScript", args.clone());
    assert_eq!(resuming["id"], opened["id"]);
    assert_eq!(resuming["resumed"], true);
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        let batch = call("terminal.read", json!({"id":opened["id"],"after":0}));
        if batch["finished"] == true {
            assert_eq!(batch["code"], 6);
            assert!(
                batch["data"]
                    .as_str()
                    .unwrap()
                    .contains("[run] [--] [--wire test]")
            );
            break;
        }
        assert!(Instant::now() < until);
        std::thread::sleep(Duration::from_millis(10));
    }
    call("terminal.close", json!({"id":opened["id"]}));
    (args, opened)
}

#[cfg(not(unix))]
fn script_sample(_: &AppContext, _: &Path, _: Value) -> (Value, Value) {
    (
        json!({"id":"platform-sample","manager":"npm","script":"wire","expected":"one","cols":80,"rows":24,"resumeOnly":false}),
        json!(flyenv_terminal::Opened {
            id: 1,
            pid: Some(42),
            resumed: false
        }),
    )
}
