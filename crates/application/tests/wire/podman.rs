// All commands, including PTY sessions, use executables under a disposable
// Podman fixture. No real VM, registry, package manager or Compose project.
use super::*;
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::Command,
    time::{Duration, Instant},
};

pub(super) fn samples() -> Value {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let home = root.join("fixture");
    fs::create_dir(&home).unwrap();
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "podman::isolated", "--ignored"])
        .env_clear()
        .env("HOME", &root)
        .env("CFFIXED_USER_HOME", &root)
        .env("PATH", "/usr/bin:/bin")
        .env("FLYENV_POC_HOME", &root)
        .env("FLYENV_PODMAN_FIXTURE", &home)
        .status()
        .unwrap();
    assert!(status.success());
    serde_json::from_slice(&fs::read(root.join("wire.json")).unwrap()).unwrap()
}

fn fixture(home: &Path) {
    let bin = home.join("bin");
    fs::create_dir(&bin).unwrap();
    let script = |tool: &str, body: &str| {
        let path = bin.join(tool);
        fs::write(&path, format!("#!/bin/sh\nset -eu\n{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    };
    script("brew", r#"test "$*" = "install --verbose podman""#);
    script(
        "docker-compose",
        r#"
if [ "$*" = "--version" ]; then echo "Docker Compose version v2.34.0"; exit 0; fi
test "$DOCKER_HOST" = "unix://$HOME/vm.sock"
test "$DOCKER_CONTEXT" = ""
if test "$*" = "-f $HOME/compose.yaml -p site down"; then touch "$HOME/stopped";exit 0;fi
test "$*" = "-f $HOME/compose.yaml -p site ps --format json"
echo '[{"Name":"web"}]'
"#,
    );
    script(
        "podman",
        r#"
case "$*" in
  "--version") echo "podman version 5.5.1";;
  "machine list --format json") echo '[{"Name":"vm","Default":true,"Running":true}]';;
  "machine inspect vm") printf '[{"Name":"vm","Default":true,"State":"running","Resources":{"CPUs":2,"Memory":2048,"DiskSize":40},"SSHConfig":{"RemoteUsername":"user","Port":5022},"ConnectionInfo":{"PodmanSocket":{"Path":"%s/vm.sock"}}}]\n' "$HOME";;
  "machine start vm"|"machine stop vm"|"machine set --cpus 2 --memory 2048 --rootful=false vm") echo "$*" >> "$HOME/machine.log";;
  "system connection ls --format json") echo '[{"Name":"other","Default":true},{"Name":"vm","URI":"ssh://user@localhost:5022"},{"Name":"vm-root","URI":"ssh://root@localhost:5022"}]';;
  "--connection vm ps -a --format json") echo '[{"Id":"c1","Names":["web"],"Image":"alpine:latest","ImageID":"i1","State":"running","Mounts":["/data"],"Command":["sh"],"Networks":["bridge"],"Ports":[{"container_port":80,"host_port":8080}]}]';;
  "--connection vm images --format json") echo '[{"Id":"i1","Names":["alpine:latest"],"Tag":"latest","Size":"2048","CreatedAt":"2026-01-01"}]';;
  "--connection vm inspect c1 --format json") echo '[{"Id":"c1","Name":"web"}]';;
  "--connection vm stop c1") :;;
  "--connection vm pull alpine:latest") echo "$*" > "$HOME/pull.log";;
  *) echo "Unexpected fixture command $*" >&2;exit 1;;
esac
"#,
    );
    fs::write(home.join("tags.json"), r#"{"alpine":["3.21"]}"#).unwrap();
}

fn finish(app: &AppContext, opened: &Value) {
    assert_eq!(opened["resumed"], false);
    let until = Instant::now() + Duration::from_secs(8);
    loop {
        let reply: Value = serde_json::from_str(
            &app.request(
                "terminal.read",
                &json!({"id":opened["id"],"after":0}).to_string(),
            )
            .unwrap(),
        )
        .unwrap();
        if reply["finished"] == true {
            assert_eq!(reply["code"], 0, "{reply}");
            break;
        }
        assert!(Instant::now() < until);
        std::thread::sleep(Duration::from_millis(25));
    }
    app.request("terminal.close", &json!({"id":opened["id"]}).to_string())
        .unwrap();
}

#[test]
#[ignore = "Run in an isolated child process"]
fn isolated() {
    let root = PathBuf::from(std::env::var_os("FLYENV_POC_HOME").unwrap());
    let home = PathBuf::from(std::env::var_os("FLYENV_PODMAN_FIXTURE").unwrap());
    assert_eq!(std::env::var_os("HOME").unwrap(), root);
    assert_eq!(home, root.join("fixture"));
    fixture(&home);
    let app = AppContext::open(root.clone()).unwrap();
    let mut data = json!({});
    let mut call = |method: &str, args: Value| -> Value {
        let result: Value = serde_json::from_str(
            &app.request(&format!("podman.ext.{method}"), &args.to_string())
                .unwrap_or_else(|e| panic!("{method}: {e:?}")),
        )
        .unwrap();
        data[method] = json!({"args":args,"result":result});
        result
    };
    let reject = |method: &str, args: Value, expected: &str| {
        let err = app
            .request(&format!("podman.ext.{method}"), &args.to_string())
            .unwrap_err();
        assert_eq!(err.code, expected, "{method}: {err:?}");
    };
    let init = call("init", json!({"force":true}));
    assert_eq!(init["version"], "5.5.1");
    assert_eq!(init["brew"], true);
    let machine = call("inspect", json!({"name":"vm"}));
    assert_eq!(init["machines"][0], machine);
    assert_eq!(machine["sshPort"], 5022);
    reject("inspect", json!({"name":"--version"}), "selection");
    reject(
        "machineAction",
        json!({"name":"vm","action":"remove","confirmed":false}),
        "selection",
    );
    let mut edit = json!({"edit":true,"form":{"name":"vm","cpus":2,"memory":2048,"disk":40,"isDefault":true,"rootful":false,"rosetta":false,"remoteUsername":"user"}});
    assert_eq!(call("saveMachine", edit.clone()), true);
    assert_eq!(
        fs::read_to_string(home.join("machine.log")).unwrap(),
        "machine stop vm\nmachine set --cpus 2 --memory 2048 --rootful=false vm\nmachine start vm\n"
    );
    edit["form"]["cpus"] = json!(0);
    reject("saveMachine", edit, "selection");
    assert_eq!(
        call(
            "machineAction",
            json!({"name":"vm","action":"start","confirmed":false})
        ),
        true
    );

    let inv = call("inventory", json!({"name":"vm","panel":"All"}));
    assert_eq!(inv["connection"]["uri"], "ssh://user@localhost:5022");
    assert_eq!(
        inv["containers"][0]["ports"][0],
        json!({"inside":80,"outside":8080})
    );
    assert_eq!(inv["images"][0]["size"], 2048);
    let mut selection = json!({"name":"vm","connection":inv["connection"],"id":"c1"});
    let info = call("containerInfo", selection.clone());
    assert_eq!(
        serde_json::from_str::<Value>(info.as_str().unwrap()).unwrap()["Name"],
        "web"
    );
    reject(
        "resourceAction",
        json!({"selection":selection,"action":"remove","confirmed":false}),
        "selection",
    );
    assert_eq!(
        call(
            "resourceAction",
            json!({"selection":selection,"action":"stop","confirmed":false})
        ),
        true
    );
    let mut stale = selection.clone();
    stale["connection"]["uri"] = json!("ssh://different");
    reject("containerInfo", stale.clone(), "selection");
    reject(
        "resourceAction",
        json!({"selection":stale,"action":"stop","confirmed":false}),
        "selection",
    );

    let tags = call("catalog", json!({}));
    assert_eq!(tags["json"], r#"{"alpine":["3.21"]}"#);
    assert_eq!(call("subdirs", json!({"name":home})), json!(["bin"]));
    reject("subdirs", json!({"name":root}), "path");
    assert_eq!(call("hasCompose", json!({})), true);
    assert_eq!(
        call("projects", json!({})),
        json!({"projects":[],"mirrors":[]})
    );
    let doc=json!({"services":{"nginx":{"image":"nginx:latest","networks":["flyenv-network"]}},"networks":{"flyenv-network":{"driver":"bridge"}}}).to_string();
    reject("preview", json!({"json":"{}"}), "compose");
    let preview = call("preview", json!({"json":doc}));
    let path = home.join("compose.yaml");
    assert!(!path.exists());
    let mut build = json!({"token":"","data":{"name":"Site","dir":path,"flag":"site","comment":"","mirror":"registry.test","json":doc,"files":[
        {"path":"nginx/conf","kind":"mkdir","content":""},
        {"path":"nginx/conf/nginx.conf","kind":"nginx","content":""}
    ]}});
    let library = call("build", build.clone());
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        preview.as_str().unwrap()
    );
    assert!(
        home.join("flyenv-docker-compose/nginx/conf/nginx.conf")
            .is_file()
    );
    assert_eq!(library["mirrors"], json!(["registry.test"]));
    reject("build", build.clone(), "overwrite");
    build["data"]["files"][0]["path"] = json!("../escape");
    reject("build", build, "path");
    let mut project = library["projects"][0].clone();
    project["comment"] = json!("updated");
    selection["id"] = project["id"].clone();
    let before = library["projects"][0].clone();
    let mut edit =
        json!({"project":project,"previous":before,"selection":selection,"confirmed":false});
    edit["project"]["paths"] = json!([home.join("invalid.txt")]);
    reject("saveProject", edit.clone(), "selection");
    assert!(!home.join("stopped").exists());
    edit["project"] = project.clone();
    let saved = call("saveProject", edit);
    assert!(home.join("stopped").exists());
    assert_eq!(saved["projects"], json!([project]));
    selection["id"] = project["id"].clone();
    assert_eq!(
        call("compose", json!({"selection":selection,"action":"ps"})),
        true
    );
    reject(
        "removeProject",
        json!({"project":project,"previous":project,"selection":selection,"confirmed":false}),
        "selection",
    );
    let removed = call(
        "removeProject",
        json!({"project":project,"previous":project,"selection":selection,"confirmed":true}),
    );
    assert_eq!(removed["projects"], json!([]));
    assert!(path.is_file());
    reject(
        "compose",
        json!({"selection":selection,"action":"ps"}),
        "selection",
    );

    let terminal = json!({"confirmed":true,"resumeOnly":false,"cols":80,"rows":24});
    let mut unconfirmed = terminal.clone();
    unconfirmed["confirmed"] = json!(false);
    reject(
        "openInstaller",
        json!({"terminal":unconfirmed}),
        "selection",
    );
    finish(&app, &call("openInstaller", json!({"terminal":terminal})));
    selection["id"] = json!("");
    let task = json!({"key":"podman-test","action":"pull","selection":selection,"value":"alpine:latest","json":"","overwrite":"","terminal":terminal});
    let mut denied = task.clone();
    denied["terminal"] = unconfirmed;
    reject("openTask", denied, "selection");
    let mut stale_task = task.clone();
    stale_task["selection"]["connection"]["uri"] = json!("ssh://changed");
    reject("openTask", stale_task, "selection");
    assert!(!home.join("pull.log").exists());
    finish(&app, &call("openTask", task));
    assert_eq!(
        fs::read_to_string(home.join("pull.log")).unwrap().trim(),
        "--connection vm pull alpine:latest"
    );
    app.shutdown().unwrap();
    fs::write(root.join("wire.json"), serde_json::to_vec(&data).unwrap()).unwrap();
}
