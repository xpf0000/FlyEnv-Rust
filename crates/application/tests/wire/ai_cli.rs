//! A fresh test process owns its environment. No credential directory, real
//! command, installer, or network operation is needed for the six clients.
use super::*;
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

pub(super) fn samples() -> Value {
    let home = tempfile::tempdir().unwrap();
    let out = home.path().join("wire.json");
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "ai_cli::isolated_profiles", "--ignored"])
        .env("FLYENV_POC_HOME", home.path())
        .env("FLYENV_AI_CLI_FIXTURE", home.path().join("fixture"))
        .env("FLYENV_AI_WIRE", &out)
        .env("FLYENV_AI_TEST_MARKER", "isolated-only")
        .status()
        .unwrap();
    assert!(status.success());
    serde_json::from_slice(&fs::read(out).unwrap()).unwrap()
}
#[test]
#[ignore = "only via samples, in a new process"]
fn isolated_profiles() {
    let root = PathBuf::from(std::env::var_os("FLYENV_POC_HOME").unwrap());
    let out = PathBuf::from(std::env::var_os("FLYENV_AI_WIRE").unwrap());
    assert_eq!(out, root.join("wire.json"));
    let home = root.join("fixture");
    assert_eq!(
        PathBuf::from(std::env::var_os("FLYENV_AI_CLI_FIXTURE").unwrap()),
        home
    );
    fs::create_dir(&home).unwrap();
    fs::create_dir(home.join("bin")).unwrap();
    let script = home.join("install");
    fs::write(
        &script,
        "#!/bin/sh\ntest -z \"$FLYENV_AI_TEST_MARKER\" || exit 93\nprintf 'fixture %s\\n' \"$1\"\n",
    )
    .unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
    let app = AppContext::open(root).unwrap();
    let home = home.canonicalize().unwrap();
    let recorder = home.join("record");
    fs::write(
        &recorder,
        "#!/bin/sh\ntest -z \"$FLYENV_AI_TEST_MARKER\" || exit 93\nexit 0\n",
    )
    .unwrap();
    fs::set_permissions(&recorder, fs::Permissions::from_mode(0o700)).unwrap();
    let dir = home.join(".kimi-code/sessions/bucket/sample");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("state.json"), "{}").unwrap();
    let drain = |id: &Value| {
        let until = std::time::Instant::now() + std::time::Duration::from_secs(8);
        loop {
            let batch: Value = serde_json::from_str(
                &app.request("terminal.read", &json!({"id":id,"after":0}).to_string())
                    .unwrap(),
            )
            .unwrap();
            if batch["finished"] == true {
                assert_eq!(batch["code"], 0);
                break;
            }
            assert!(std::time::Instant::now() < until);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    };
    let mut data = json!({});
    for client in flyenv_ai_cli::CLIENTS {
        let flag = client.manifest().type_flag;
        let mut sample = json!({});
        for (name, args) in [
            ("checkInstalled", json!({"force":true})),
            ("getConfigPath", json!({})),
            (
                "commonConfig",
                json!({"text":if matches!(flag,"codex"|"kimi"){""}else{"{}"},"edits":[]}),
            ),
            (
                "openTerminal",
                json!({"confirmed":true,"resumeOnly":false,"cols":90,"rows":24}),
            ),
        ] {
            let result: Value = serde_json::from_str(
                &app.request(&format!("{flag}.ext.{name}"), &args.to_string())
                    .unwrap(),
            )
            .unwrap();
            match name {
                "commonConfig" => assert_eq!(result["text"], args["text"]),
                "checkInstalled" => assert_eq!(result, ""),
                "getConfigPath" => assert!(result.as_array().unwrap().iter().all(|f| {
                    PathBuf::from(f["path"].as_str().unwrap())
                        .starts_with(home.canonicalize().unwrap())
                })),
                _ => {
                    drain(&result["id"]);
                    app.request("terminal.close", &json!({"id":result["id"]}).to_string())
                        .unwrap();
                }
            }
            sample[name] = json!({"args":args,"result":result});
        }
        if flag == "openCode" {
            let tool = home.join("bin/opencode");
            fs::write(
                &tool,
                "#!/bin/sh\ntest -z \"$FLYENV_AI_TEST_MARKER\" || exit 93\necho '[]'\n",
            )
            .unwrap();
            fs::set_permissions(&tool, fs::Permissions::from_mode(0o700)).unwrap();
        }
        for (name, args) in [
            ("listSessions", json!({})),
            ("deleteSessions", json!({"ids":[]})),
        ] {
            let result: Value = serde_json::from_str(
                &app.request(&format!("{flag}.ext.{name}"), &args.to_string())
                    .unwrap(),
            )
            .unwrap();
            sample[name] = json!({"args":args,"result":result});
        }
        let launch = json!({"mode":"resume","id":"sample","workDir":""});
        let reply = app.request(&format!("{flag}.ext.launchSession"), &launch.to_string());
        if flag == "kimi" {
            assert_eq!(reply.unwrap(), "true");
            let bin = home.join("bin/kimi");
            fs::copy(&recorder, &bin).unwrap();
            let args = json!({"session":{"id":"sample","workDir":"","mode":"export"},"terminal":{"cols":80,"rows":24,"confirmed":true,"resumeOnly":false}});
            let result: Value = serde_json::from_str(
                &app.request("kimi.ext.exportSession", &args.to_string())
                    .unwrap(),
            )
            .unwrap();
            drain(&result["id"]);
            app.request("terminal.close", &json!({"id":result["id"]}).to_string())
                .unwrap();
            sample["exportSession"] = json!({"args":args,"result":result});
        } else {
            assert!(reply.is_err());
        }
        sample["launchSession"] = json!({"args":launch,"result":flag=="kimi"});
        let tool = match flag {
            "claudeCode" => Some("claude"),
            "codex" => Some("codex"),
            "copilotCli" => Some("copilot"),
            _ => None,
        };
        if let Some(tool) = tool {
            let file = home.join("bin").join(tool);
            fs::write(
                &file,
                r#"#!/bin/sh
test -z "$FLYENV_AI_TEST_MARKER" || exit 93
case "$1" in
  plugin) echo '{"installed":[{"id":"a@m","installed":true,"enabled":true}],"available":[{"id":"b@m","pluginId":"b@m"}]}' ;;
  skill) printf '[{"name":"sample","path":"%s/.copilot/skills/sample/SKILL.md"}]' "$HOME" ;;
  *) echo '[]' ;;
esac
"#,
            )
            .unwrap();
            fs::set_permissions(file, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let kind = if flag == "openCode" { "remote" } else { "http" };
        for (name, args) in [
            (
                "addMcp",
                json!({"name":"sample","type":kind,"commandOrUrl":"https://example.invalid","token":""}),
            ),
            ("listMcp", json!({})),
            ("removeMcp", json!({"name":"sample"})),
        ] {
            let result: Value = serde_json::from_str(
                &app.request(&format!("{flag}.ext.{name}"), &args.to_string())
                    .unwrap(),
            )
            .unwrap();
            if name == "listMcp" {
                if !matches!(flag, "copilotCli" | "codex") {
                    assert_eq!(result[0]["name"], "sample");
                }
            } else {
                assert_eq!(result, true);
            }
            sample[name] = json!({"args":args,"result":result});
        }
        let mut invoke = |name: &str, args: Value| -> Value {
            let result: Value = serde_json::from_str(
                &app.request(&format!("{flag}.ext.{name}"), &args.to_string())
                    .unwrap_or_else(|e| panic!("{flag} {name} {e:?}")),
            )
            .unwrap();
            sample[name] = json!({"args":args,"result":result});
            result
        };
        match flag {
            "kimi" => {
                let dir = home.join(".kimi-code/logs");
                fs::create_dir_all(&dir).unwrap();
                fs::write(dir.join("main.log"), "sample").unwrap();
                assert_eq!(invoke("logFiles", json!({})), json!(["main.log"]));
            }
            "openCode" => {
                invoke("getStats", json!({"days":0}));
                invoke("listProviders", json!({}));
            }
            "claudeCode" | "codex" => {
                if flag == "claudeCode" {
                    invoke("listMarketplaces", json!({}));
                }
                let plugins = invoke("listPlugins", json!({}));
                assert_eq!(plugins.as_array().unwrap().len(), 2, "{plugins}");
                assert_eq!(
                    invoke("changePlugin", json!({"pluginId":"a@m","action":"disable"})),
                    true
                );
                let result = invoke(
                    "installPlugin",
                    json!({"pluginId":"b@m","terminal":{"confirmed":true,"resumeOnly":false,"cols":80,"rows":24}}),
                );
                drain(&result["id"]);
                app.request("terminal.close", &json!({"id":result["id"]}).to_string())
                    .unwrap();
            }
            "antigravity" | "copilotCli" => {
                let dir = if flag == "antigravity" {
                    assert_eq!(invoke("prepareSkillsDir", json!({})), true);
                    home.join(".gemini/antigravity-cli")
                } else {
                    home.join(".copilot")
                }
                .join("skills/sample");
                fs::create_dir_all(&dir).unwrap();
                fs::write(dir.join("SKILL.md"), "example").unwrap();
                let rows = invoke("listSkills", json!({}));
                let id = &rows[0]["id"];
                let doc = invoke("readSkill", json!({"id":id}));
                assert_eq!(doc["text"], "example");
                invoke(
                    "saveSkill",
                    json!({"id":id,"text":"updated","revision":doc["revision"]}),
                );
                assert_eq!(fs::read_to_string(dir.join("SKILL.md")).unwrap(), "updated");
                assert_eq!(invoke("openSkillsDir", json!({})), true);
                for action in ["openSkillDir", "revealSkillFile"] {
                    assert_eq!(invoke(action, json!({"id":id})), true);
                }
            }
            _ => unreachable!(),
        }
        data[flag] = sample;
    }
    data["openclaw"] = openclaw(&app, &home, &drain);
    data["hermes"] = hermes(&app, &home, drain);
    app.shutdown().unwrap();
    fs::write(out, serde_json::to_vec(&data).unwrap()).unwrap()
}

fn hermes(app: &AppContext, home: &std::path::Path, drain: impl Fn(&Value)) -> Value {
    let root = home.join(".hermes");
    let skill = root.join("skills/tools/demo");
    fs::create_dir_all(&skill).unwrap();
    fs::create_dir_all(root.join("logs")).unwrap();
    fs::write(root.join("logs/hermes.log"), "test").unwrap();
    fs::write(root.join("config.yaml"), "other: true\n").unwrap();
    fs::write(skill.join("SKILL.md"), "# Sample").unwrap();
    let bin = home.join("bin/hermes");
    fs::write(
        &bin,
        r#"#!/bin/sh
case "$1 $2" in
 '--version ') echo 'Hermes 1.0.1';;
 'gateway status')
   test ! -e status-fail || exit 79
   if test -e running; then echo 'User gateway service is running PID: 321';else echo 'User gateway service is stopped';fi;;
 'gateway start') touch running; exit 1;;
 'gateway stop') rm -f running; test ! -e stop-fail;;
 'sessions list') echo 'sample   yesterday   tui   example';;
 'sessions delete') test "$3" = "example";;
 'skills list')
   echo '│ demo │ tools │ hub │ trusted │'
   if test -e duplicate; then echo '│ demo │ other │ builtin │ trusted │';fi;;
 'skills browse') echo '│ 1 │ demo │ Test │ official │ trusted │';;
 'skills inspect') echo 'preview';;
 *) exit 90;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    let mut sample = json!({});
    let mut invoke = |name: &str, args: Value| {
        let result: Value = serde_json::from_str(
            &app.request(&format!("hermes.ext.{name}"), &args.to_string())
                .unwrap(),
        )
        .unwrap();
        sample[name] = json!({"args":args,"result":result});
        result
    };
    assert_eq!(
        invoke("checkInstalled", json!({"force":true})),
        "Hermes 1.0.1"
    );
    assert_eq!(invoke("getConfigPath", json!({}))[2]["name"], "SOUL.md");
    assert_eq!(invoke("gatewayStatus", json!({}))["installed"], true);
    assert_eq!(
        invoke("setGateway", json!({"running":false}))["running"],
        false
    );
    let request = |running| {
        app.request(
            "hermes.ext.setGateway",
            &json!({"running":running}).to_string(),
        )
    };
    fs::write(home.join("status-fail"), "").unwrap();
    assert!(request(false).is_err());
    fs::remove_file(home.join("status-fail")).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&request(true).unwrap()).unwrap()["running"],
        true
    );
    fs::write(home.join("stop-fail"), "").unwrap();
    assert!(request(false).is_err());
    assert_eq!(invoke("gatewayStatus", json!({}))["running"], false);
    assert_eq!(invoke("logFiles", json!({}))[0], "hermes.log");
    assert_eq!(invoke("listSessions", json!({}))[0]["id"], "example");
    let mut req = json!({"action":"deleteSession","item":"wrong","terminal":{"confirmed":true,"resumeOnly":false,"cols":90,"rows":24}});
    assert!(
        app.request("hermes.ext.openTerminal", &req.to_string())
            .is_err()
    );
    req["item"] = json!("example");
    let opened = invoke("openTerminal", req);
    drain(&opened["id"]);
    assert_eq!(invoke("installedSkills", json!({}))[0]["name"], "demo");
    assert_eq!(invoke("openSkillsDir", json!({})), true);
    let selection = json!({"name":"demo","category":"tools"});
    let doc = invoke("readSkill", selection.clone());
    invoke(
        "saveSkill",
        json!({"selection":selection,"text":"# Edited","revision":doc["revision"]}),
    );
    assert_eq!(
        fs::read_to_string(skill.join("SKILL.md")).unwrap(),
        "# Edited"
    );
    invoke(
        "skillAction",
        json!({"selection":selection,"action":"disable","confirmed":false}),
    );
    assert!(
        fs::read_to_string(root.join("config.yaml"))
            .unwrap()
            .contains("demo")
    );
    let query = json!({"source":"all","page":1,"size":20,"query":""});
    assert_eq!(invoke("browseSkills", query)["list"][0]["name"], "demo");
    assert_eq!(invoke("inspectSkill", json!({"name":"demo"})), "preview");
    let config = root.join("config.yaml");
    fs::write(&config, "skills: malformed").unwrap();
    assert!(invoke("installedSkills", json!({}))[0]["enabled"].is_null());
    let reject = |action: &str| {
        let args = json!({"selection":selection,"action":action,"confirmed":true});
        assert!(
            app.request("hermes.ext.skillAction", &args.to_string())
                .is_err()
        );
    };
    reject("disable");
    assert_eq!(fs::read_to_string(&config).unwrap(), "skills: malformed");
    fs::write(&config, "skills: {}").unwrap();
    fs::write(home.join("duplicate"), "").unwrap();
    assert_eq!(
        invoke("installedSkills", json!({}))
            .as_array()
            .unwrap()
            .len(),
        2
    );
    for action in ["update", "reset", "uninstall"] {
        reject(action);
    }
    sample
}

fn openclaw(app: &AppContext, home: &std::path::Path, drain: impl Fn(&Value)) -> Value {
    for (name, body) in [
        (
            "openclaw",
            r#"#!/bin/sh
case "$1 $2" in
 '--version ') test ! -e bad-version || exit 73; echo "OpenClaw 2026.7.1-2";;
 'gateway status')
   test ! -e broken || exit 77
   echo 'Dashboard: http://127.0.0.1:18789/'
   if test -e bootstrapped; then echo 'Connectivity probe: ok';else echo 'RPC probe: failed';fi;;
 'gateway start') touch starting;exit 1;;
 'gateway stop') test ! -e refuse || exit 1; rm bootstrapped;;
 'update ') echo updated > "$HOME/done";;
 *) exit 90;;
esac
"#,
        ),
        (
            "launchctl",
            r#"#!/bin/sh
set -eu
test -e starting
test "$1" = bootstrap
test "$2" = "gui/$(id -u)"
test "$3" = "$HOME/Library/LaunchAgents/ai.openclaw.gateway.plist"
touch bootstrapped
"#,
        ),
    ] {
        let bin = home.join("bin").join(name);
        fs::write(&bin, body).unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let mut sample = json!({});
    let mut invoke = |name: &str, args: Value| {
        let result: Value = serde_json::from_str(
            &app.request(&format!("openclaw.ext.{name}"), &args.to_string())
                .unwrap(),
        )
        .unwrap();
        sample[name] = json!({"args":args,"result":result});
        result
    };
    assert_eq!(
        invoke("checkInstalled", json!({"force":true})),
        "OpenClaw 2026.7.1-2"
    );
    assert_eq!(
        invoke("getConfigPath", json!({}))[0]["name"],
        "openclaw.json"
    );
    assert_eq!(
        invoke("gatewayStatus", json!({"force":false}))["stopped"],
        true
    );
    assert_eq!(
        invoke("setGateway", json!({"running":true}))["running"],
        true
    );
    assert_eq!(
        invoke("gatewayStatus", json!({"force":false}))["dashboard"],
        "http://127.0.0.1:18789/"
    );
    fs::write(home.join("refuse"), "").unwrap();
    assert!(
        app.request("openclaw.ext.setGateway", r#"{"running":false}"#)
            .is_err()
    );
    fs::remove_file(home.join("refuse")).unwrap();
    assert_eq!(
        invoke("setGateway", json!({"running":false}))["running"],
        false
    );
    fs::write(home.join("broken"), "").unwrap();
    assert!(
        app.request("openclaw.ext.gatewayStatus", r#"{"force":true}"#)
            .is_err()
    );
    let mut req = json!({"action":"command","item":"openclaw update; echo extra","terminal":{"confirmed":true,"resumeOnly":false,"cols":90,"rows":24}});
    assert!(
        app.request("openclaw.ext.openTerminal", &req.to_string())
            .is_err()
    );
    req["item"] = json!("openclaw update");
    let opened = invoke("openTerminal", req);
    drain(&opened["id"]);
    assert!(home.join("done").exists());
    fs::write(home.join("bad-version"), "").unwrap();
    assert!(
        app.request("openclaw.ext.checkInstalled", r#"{"force":true}"#)
            .is_err()
    );
    sample
}
