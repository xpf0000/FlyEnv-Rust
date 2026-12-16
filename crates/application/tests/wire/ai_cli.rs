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
    app.shutdown().unwrap();
    fs::write(out, serde_json::to_vec(&data).unwrap()).unwrap()
}
