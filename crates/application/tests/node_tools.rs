//! Node version managers with private HOME, PATH and real managed PTYs. Every
//! mutating tool, including the downloader, is an offline fixture.
#![cfg(target_os = "macos")]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant},
};

const STATUS: &str = "node.ext.managerStatus";
const OPEN: &str = "node.ext.managerOpen";
const CHILD: &str = "FLYENV_NODE_MANAGERS_TEST";
const SCRIPT: &str = r#"#!/bin/sh
set -eu
cmd=${0##*/}
case "$cmd $*" in
    'node -v') echo v22.3.4; exit 0 ;;
    'brew --cellar') echo "$HOMEBREW_PREFIX/Cellar"; exit 0 ;;
    'brew --prefix') echo "$HOMEBREW_PREFIX"; exit 0 ;;
    'npm run demo'|'npx nuxi@latest init')
        [ "$0" = "${PATH%%:*}/$cmd" ] && [ -t 0 ] && [ -t 1 ] || exit 73
        echo "waiting $0"
        IFS= read -r line
        [ "$line" = proceed ] || exit 74
        exit 0 ;;
esac
[ "$PWD" = "$HOME" ] && [ -z "${PREFIX+x}" ] || exit 70
# Only explicit installs and changes receive the app proxy. Default
# switches, manager discovery and unrelated PTYs keep the parent value.
case "$cmd $*" in
    "fnm install "*|"fnm uninstall "*|"nvm-fixture install "*|"nvm-fixture uninstall "*|    "brew install "*|"port "*|"curl "*) [ "$https_proxy" = http://127.0.0.1:3999 ] || exit 71 ;;
    *) [ "$https_proxy" = http://127.0.0.1:3128 ] || exit 71 ;;
esac
[ "$(command -v brew)" = "$HOMEBREW_PREFIX/bin/brew" ] || exit 75
case "$cmd $*" in
    'fnm --version')
        if [ "$0" = "$HOMEBREW_PREFIX/bin/fnm" ]; then echo 'fnm 1.37.0'; else echo 'fnm 1.39.0'; fi
        exit 0 ;;
    'fnm ls') [ ! -e "$HOME/bad-ls" ] || exit 3
        printf ' * v8.1.2\n * v22.3.4 default, lts-iron\n * system\n'; exit 0 ;;
    'fnm env --shell zsh')
        if [ -e "$HOME/alternate-marker" ]; then printf 'export FNM_DIR="%s/alternate"\n' "$HOME"; exit 0; fi
        printf 'export FNM_DIR="%s/FNM root"\necho bad > "$HOME/evaluated"\n' "$HOME"; exit 0 ;;
    'nvm-fixture --version') echo '0.40.4'; exit 0 ;;
    'nvm-fixture ls')
        printf '%s\n' '-> v22.3.4' '   v9.1.0' 'default -> 9 (-> v9.1.0)' 'node -> v33.0.1'; exit 0 ;;
esac
[ -t 0 ] && [ -t 2 ] || exit 72
echo "$cmd $*" >> "$HOME/actions"
case "$cmd" in
    curl)
        echo 'echo done >> "$HOME/official"'
        [ ! -e "$HOME/fail-download" ] || exit 19 ;;
    port)
        [ ! -e "$HOME/fail-port" ] || exit 20 ;;
    fnm|nvm-fixture)
        if [ -e "$HOME/pause-$cmd" ]; then
            echo waiting
            IFS= read -r line
            [ "$line" = proceed ] || exit 22
        fi ;;
esac
"#;

fn executable(file: &Path) {
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, SCRIPT).unwrap();
    fs::set_permissions(file, fs::Permissions::from_mode(0o700)).unwrap();
}

fn request(tool: &str, action: &str, version: &str) -> Value {
    json!({"tool":tool, "action":action, "version":version, "source":"shell",
        "confirmed":true, "deactivateLibuuid":false, "resumeOnly":false, "cols":80, "rows":24})
}

struct Fixture<'a> {
    app: AppContext,
    home: &'a Path,
}

impl Fixture<'_> {
    fn call(&self, route: &str, args: &Value) -> Value {
        let text = self
            .app
            .request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route} {args}: {e}"));
        serde_json::from_str(&text).unwrap()
    }

    fn reject(&self, route: &str, args: &Value, code: &str) {
        let error = self.app.request(route, &args.to_string()).unwrap_err();
        assert_eq!(error.code, code, "{error}");
    }

    fn wait(&self, id: &Value, ready: impl Fn(&Value) -> bool) -> Value {
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            let batch = self.call("terminal.read", &json!({"id":id}));
            if ready(&batch) {
                return batch;
            }
            assert!(
                batch["finished"] == false && Instant::now() < deadline,
                "{batch}"
            );
            thread::sleep(Duration::from_millis(25));
        }
    }

    fn finish(&self, id: &Value) -> Value {
        let end = self.wait(id, |batch| batch["finished"] == true);
        let closed = self.call("terminal.close", &json!({"id":id}));
        assert_eq!(closed["code"], end["code"]);
        assert!(end["error"].is_null(), "{end}");
        end
    }

    fn run(&self, req: &Value, code: u32) {
        let opened = self.call(OPEN, req);
        let batch = self.finish(&opened["id"]);
        assert_eq!(batch["code"], code, "{req}: {batch}");
        assert!(!batch.to_string().contains("127.0.0.1:3999"));
    }

    fn installers(&self) {
        let probe = self.call(STATUS, &json!({"tool":"nvm"}));
        assert_eq!(
            probe,
            json!({"installed":false,"version":"","current":"","versions":[],"brew":true,"port":true})
        );
        let mut req = request("nvm", "installTool", "");
        req["confirmed"] = json!(false);
        self.reject(OPEN, &req, "confirmation");
        req["confirmed"] = json!(true);
        req["source"] = json!("port");
        self.reject(OPEN, &req, "confirmation");
        assert!(!self.home.join("actions").exists());
        req["deactivateLibuuid"] = json!(true);
        let fail = self.home.join("fail-port");
        fs::write(&fail, "").unwrap();
        self.run(&req, 20);
        fs::remove_file(fail).unwrap();
        self.run(&req, 0);
        req["source"] = json!("brew");
        req["deactivateLibuuid"] = json!(false);
        self.run(&req, 0);
        let fail = self.home.join("fail-download");
        fs::write(&fail, "").unwrap();
        self.run(&request("fnm", "installTool", ""), 19);
        assert!(!self.home.join("official").exists());
        fs::remove_file(fail).unwrap();
        self.run(&request("nvm", "installTool", ""), 0);
        assert_eq!(
            fs::read_to_string(self.home.join("official")).unwrap(),
            "done\n"
        );
        let actions = fs::read_to_string(self.home.join("actions")).unwrap();
        assert!(actions.starts_with("port -f deactivate libuuid\nport -f deactivate libuuid\nport clean -v nvm\nport install -v nvm\nbrew install --verbose nvm\n"));
        assert!(actions.contains(" https://fnm.vercel.app/install\n"));
        assert!(
            actions.ends_with(" https://raw.githubusercontent.com/nvm-sh/nvm/v0.40.4/install.sh\n")
        );
    }

    fn first_install(&self) {
        let brew = self.home.join("Brew fixture/opt/nvm");
        fs::create_dir_all(brew.join("libexec")).unwrap();
        fs::write(brew.join("nvm.sh"), "echo unexpected > \"$HOME/wrapper\"\n").unwrap();
        fs::write(
            brew.join("libexec/nvm.sh"),
            r#"
[ "$NVM_DIR" = "$HOME/nvm custom" ] && [ "$1" = --no-use ] || return 77
nvm() {
    case "$*" in
        --version) echo 0.40.4 ;;
        'ls --no-alias')
            IFS= read -r code < "$HOME/nvm-exit"
            IFS= read -r line < "$HOME/nvm-output"
            printf '%15s\n' "$line"
            return "$code" ;;
        'install 22.3.4') "$HOME/tools/nvm-fixture" "$@" ;;
        *) return 78 ;;
    esac
}
"#,
        )
        .unwrap();
        let nvm = json!({"tool":"nvm"});
        for (code, line, empty) in [
            (3, "N/A", true),
            (2, "N/A *", false),
            (3, "default -> N/A *", false),
            (3, "N/A *", true),
        ] {
            fs::write(self.home.join("nvm-exit"), format!("{code}\n")).unwrap();
            fs::write(self.home.join("nvm-output"), format!("{line}\n")).unwrap();
            if empty {
                let status = self.call(STATUS, &nvm);
                assert_eq!(status["version"], "0.40.4");
                assert_eq!(status["installed"], true);
                assert_eq!(status["versions"], json!([]));
                assert_eq!(status["current"], "");
            } else {
                self.reject(STATUS, &nvm, "managerFailed");
            }
        }
        assert!(!self.home.join("nvm custom").exists());
        assert!(!self.home.join("wrapper").exists());
        self.run(&request("nvm", "install", "22.3.4"), 0);
        assert!(
            fs::read_to_string(self.home.join("actions"))
                .unwrap()
                .ends_with("nvm-fixture install 22.3.4\n")
        );
    }

    fn discovered_root(&self) {
        executable(&self.home.join("Brew fixture/bin/fnm"));
        let probe = || self.call(STATUS, &json!({"tool":"fnm"}));
        let inventory = |mode: &str| {
            self.call(
                "application.installed",
                &json!({"mode":mode,"targets":[{"module":"node","dirs":[]}]}),
            )[0]
            .clone()
        };
        let bin = self
            .home
            .join("alternate/node-versions/v22.3.4/installation/bin/node");
        executable(&bin);
        assert_eq!(probe()["version"], "fnm 1.37.0");
        assert_eq!(inventory("load")["state"], "ready");
        probe();
        assert_eq!(inventory("cached")["state"], "ready");
        fs::create_dir(self.home.join("alternate-marker")).unwrap();
        probe();
        assert_eq!(inventory("cached")["state"], "stale");
        assert!(
            inventory("load")["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|item| item["bin"] == json!(bin))
        );
        fs::remove_dir(self.home.join("alternate-marker")).unwrap();
    }

    fn versions(&self) {
        executable(&self.home.join("tools/fnm"));
        let root = self.home.join("nvm custom");
        fs::create_dir(&root).unwrap();
        fs::write(
            root.join("nvm.sh"),
            r#"
[ "$NVM_DIR" = "$HOME/nvm custom" ] || return 76
nvm() { "$HOME/tools/nvm-fixture" "$@"; }
"#,
        )
        .unwrap();
        let fnm = json!({"tool":"fnm"});
        let nvm = json!({"tool":"nvm"});
        fs::write(self.home.join("bad-ls"), "").unwrap();
        self.reject(STATUS, &fnm, "managerFailed");
        let status = self.call(STATUS, &nvm);
        assert_eq!(status["current"], "9.1.0");
        assert_eq!(status["versions"], json!(["22.3.4", "9.1.0"]));
        fs::remove_file(self.home.join("bad-ls")).unwrap();
        let status = self.call(STATUS, &fnm);
        assert_eq!(status["current"], "22.3.4");
        assert_eq!(status["version"], "fnm 1.39.0");
        assert_eq!(status["versions"], json!(["22.3.4", "8.1.2"]));
        assert!(!self.home.join("evaluated").exists());
        for version in ["", "22", "-v", "20.3.1; false", "01.2.3", "1.2.3\n"] {
            self.reject(OPEN, &request("fnm", "install", version), "argument");
        }
        self.reject(OPEN, &request("fnm", "install", "22.3.4"), "superseded");
        self.reject(OPEN, &request("nvm", "installTool", ""), "superseded");
        self.reject(OPEN, &request("nvm", "uninstall", "15.3.1"), "superseded");

        let flag = self.home.join("pause-fnm");
        fs::write(&flag, "").unwrap();
        let mut req = request("fnm", "install", "25.1.2");
        let id = self.call(OPEN, &req)["id"].clone();
        self.wait(&id, |batch| {
            batch["data"].as_str().unwrap().contains("waiting")
        });
        req["resumeOnly"] = json!(true);
        req["confirmed"] = json!(false);
        let resumed = self.call(OPEN, &req);
        assert!(resumed["resumed"] == true && resumed["id"] == id);
        self.reject(STATUS, &fnm, "busy");
        self.reject(OPEN, &request("fnm", "default", "22.3.4"), "busy");
        self.run(&request("nvm", "default", "22.3.4"), 0);
        self.call("terminal.write", &json!({"id":id,"data":"proceed\n"}));
        assert_eq!(self.finish(&id)["code"], 0);
        self.reject(OPEN, &req, "terminal");
        fs::remove_file(flag).unwrap();
        self.run(&request("fnm", "default", "8.1.2"), 0);
        self.run(&request("nvm", "install", "25.1.2"), 0);
        executable(&root.join("versions/node/v22.3.4/bin/node"));
        self.run(&request("nvm", "uninstall", "22.3.4"), 0);
        let log = fs::read_to_string(self.home.join("actions")).unwrap();
        assert_eq!(log.matches("fnm install 25.1.2").count(), 1);
        assert!(log.ends_with("nvm-fixture alias default 22.3.4\nfnm default 8.1.2\nnvm-fixture install 25.1.2\nnvm-fixture uninstall 22.3.4\n"));
    }

    fn runtime_guard(&self) {
        let bin = self
            .home
            .join("FNM root/node-versions/v22.3.4/installation/bin/node");
        executable(&bin);
        let scan = self.call(
            "application.installed",
            &json!({"mode":"refresh","targets":[{"module":"node","dirs":[]}]}),
        );
        assert!(
            scan[0]["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["bin"] == json!(bin) && row["source"] == "fnm"),
            "{scan}"
        );
        let dir = self.home.join("project");
        fs::create_dir(&dir).unwrap();
        let before = self.call("node.ext.projects", &json!({}));
        let saved = self.call("node.ext.saveProject", &json!({"revision":before["revision"],"project":{
            "id":"","path":dir,"comment":"","isService":true,"binBin":bin,"binVersion":"","binPath":"",
            "commandType":"command","runCommand":"exec /bin/sleep 60","runFile":"",
            "projectPort":3000,"additionalProjectPorts":[],"configPath":[],"logPath":[],"pidPath":"",
            "isSudo":false,"envVarType":"none","envVar":"","envFile":"","runInTerminal":false
        }}));
        let project = json!({"id":saved["items"][0]["id"]});
        self.call("node.ext.projectStart", &project);
        let req = request("fnm", "uninstall", "22.3.4");
        self.reject(OPEN, &req, "running");
        self.call("node.ext.projectStop", &project);
        let binding = |enabled: bool| {
            let env = self.call("application.commandEnvironment", &json!({}));
            assert_eq!(env["isolated"], true);
            json!({"module":"node","bin":bin,"enabled":enabled,"revision":env["revision"],"confirmed":false})
        };
        self.call("application.setCommandPath", &binding(true));
        self.reject(OPEN, &req, "inUse");
        self.call("application.setCommandPath", &binding(false));
        fs::write(self.home.join("pause-fnm"), "").unwrap();
        let id = self.call(OPEN, &req)["id"].clone();
        self.wait(&id, |batch| {
            batch["data"].as_str().unwrap().contains("waiting")
        });
        self.reject("node.ext.projectStart", &project, "busy");
        self.reject("application.setCommandPath", &binding(true), "busy");
        self.call("terminal.write", &json!({"id":id,"data":"\x03"}));
        assert_ne!(self.finish(&id)["code"], 0);
        self.call("node.ext.projectStart", &project);
        self.call("node.ext.projectStop", &project);
    }

    fn inherited_runtime_guard(&self) {
        let bin = self
            .home
            .join("FNM root/node-versions/v22.3.4/installation/bin/node");
        let mut list = self.call("node.ext.projects", &json!({}));
        let mut project = list["items"][0].take();
        for key in ["binBin", "binVersion", "binPath"] {
            project[key] = json!("");
        }
        project["envVarType"] = json!("specify");
        project["envVar"] = json!(format!("PATH={}", bin.parent().unwrap().display()));
        self.call(
            "node.ext.saveProject",
            &json!({"revision":list["revision"],"project":project}),
        );
        let project = json!({"id":project["id"]});
        let remove = request("fnm", "uninstall", "22.3.4");
        self.call("node.ext.projectStart", &project);
        self.reject(OPEN, &remove, "running");
        self.call("node.ext.projectStop", &project);
        std::os::unix::fs::symlink(&bin, self.home.join("tools/node")).unwrap();
        executable(&self.home.join("tools/npx"));
        let dir = self.home.join("implicit");
        fs::create_dir(&dir).unwrap();
        self.app.picked_creation_directory("node", &dir).unwrap();
        let args = json!({"dir":dir,"framework":"Nuxt","version":"*","bin":"","confirmed":true,
                         "cols":80,"rows":24,"resumeOnly":false});
        let id = self.call("node.ext.createProject", &args)["id"].clone();
        self.wait(&id, |batch| {
            batch["data"].as_str().unwrap().contains("waiting")
        });
        let link = self.home.join("tools/node");
        fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(
            self.home.join("nvm custom/versions/node/v22.3.4/bin/node"),
            &link,
        )
        .unwrap();
        let mut resumed = args.clone();
        resumed["resumeOnly"] = json!(true);
        let opened = self.call("node.ext.createProject", &resumed);
        assert_eq!(opened["id"], id);
        assert_eq!(opened["resumed"], true);
        self.reject(OPEN, &remove, "running");
        self.call("terminal.write", &json!({"id":id,"data":"proceed\n"}));
        assert_eq!(self.finish(&id)["code"], 0);
    }

    fn terminal_guards(&self) {
        let runtimes = [
            (
                "fnm",
                self.home
                    .join("FNM root/node-versions/v22.3.4/installation/bin/node"),
            ),
            (
                "nvm",
                self.home.join("nvm custom/versions/node/v22.3.4/bin/node"),
            ),
        ];
        for (_, bin) in &runtimes {
            executable(&bin.with_file_name("npm"));
            executable(&bin.with_file_name("npx"));
        }
        fs::write(
            self.home.join("project/package.json"),
            r#"{"scripts":{"demo":"fixture"}}"#,
        )
        .unwrap();
        fs::write(self.home.join("pause-nvm-fixture"), "").unwrap();
        self.call(
            "application.installed",
            &json!({"mode":"refresh","targets":[{"module":"node","dirs":[]}]}),
        );
        for (tool, bin) in runtimes {
            // The version number is identical across managers. Select by the
            // verified executable and check which sibling each PTY ran.
            let list = self.call("node.ext.projects", &json!({}));
            let mut project = list["items"][0].clone();
            project["binBin"] = json!(bin);
            self.call(
                "node.ext.saveProject",
                &json!({"revision":list["revision"],"project":project}),
            );
            let dir = self.home.join(format!("template-{tool}"));
            fs::create_dir(&dir).unwrap();
            self.app.picked_creation_directory("node", &dir).unwrap();
            let create = json!({"dir":dir,"framework":"Nuxt","version":"*","bin":bin,
                "confirmed":true,"cols":80,"rows":24,"resumeOnly":false});
            let script = json!({"id":project["id"],"manager":"npm","script":"demo",
                "expected":"fixture","cols":80,"rows":24,"resumeOnly":false});
            let remove = request(tool, "uninstall", "22.3.4");
            let operations = [
                ("node.ext.createProject", &create, "npx"),
                ("node.ext.runScript", &script, "npm"),
            ];
            for (route, args, sibling) in operations {
                let id = self.call(route, args)["id"].clone();
                let marker = format!("waiting {}", bin.with_file_name(sibling).display());
                self.wait(&id, |batch| {
                    batch["data"].as_str().unwrap().contains(&marker)
                });
                self.reject(OPEN, &remove, "running");
                self.call("terminal.write", &json!({"id":id,"data":"proceed\n"}));
                assert_eq!(self.finish(&id)["code"], 0);
            }
            let id = self.call(OPEN, &remove)["id"].clone();
            self.wait(&id, |batch| {
                batch["data"].as_str().unwrap().contains("waiting")
            });
            for (route, args, _) in operations {
                self.reject(route, args, "busy");
            }
            self.call("terminal.write", &json!({"id":id,"data":"\x03"}));
            assert_ne!(self.finish(&id)["code"], 0);
        }
    }
}

#[test]
fn node_manager_sessions() {
    let Some(root) = env::var_os(CHILD) else {
        let tmp = tempfile::Builder::new()
            .prefix("flyenv-node-tools-")
            .tempdir_in("/tmp")
            .unwrap();
        let home = tmp.path().canonicalize().unwrap();
        let status = Command::new(env::current_exe().unwrap())
            .args(["--exact", "node_manager_sessions", "--nocapture"])
            .env_clear()
            .current_dir(&home)
            .env(CHILD, &home)
            .env("HOME", &home)
            .env("TMPDIR", &home)
            .env("ZDOTDIR", &home)
            // A host installation can win over HOMEBREW_PREFIX if the
            // private brew is not discoverable on the fixture PATH.
            .env(
                "PATH",
                env::join_paths([home.join("tools"), home.join("Brew fixture/bin")]).unwrap(),
            )
            .env("HOMEBREW_PREFIX", home.join("Brew fixture"))
            .env("NVM_DIR", home.join("nvm custom"))
            .env("PREFIX", "must be unset")
            .env("BASH_ENV", home.join("startup"))
            .env("https_proxy", "http://127.0.0.1:3128")
            .env("FLYENV_POC_HOME", home.join("data"))
            .env("FLYENV_DATA_ROOT", home.join("data"))
            .status()
            .unwrap();
        assert!(status.success());
        return;
    };
    let root = Path::new(&root);
    assert_eq!(root.parent(), Some(Path::new("/private/tmp")));
    assert!(
        root.file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("flyenv-node-tools-")
    );
    assert_eq!(env::current_dir().unwrap(), root);
    assert_eq!(env::var_os("HOME").unwrap(), root.as_os_str());
    assert_eq!(
        env::var_os("PATH").unwrap(),
        env::join_paths([root.join("tools"), root.join("Brew fixture/bin")]).unwrap()
    );
    assert_eq!(fs::read_dir(root).unwrap().count(), 0);
    executable(&root.join("Brew fixture/bin/brew"));
    for cmd in ["port", "curl", "nvm-fixture"] {
        executable(&root.join("tools").join(cmd));
    }
    fs::write(root.join("startup"), "exit 79\n").unwrap();
    let f = Fixture {
        app: AppContext::open(root.join("data")).unwrap(),
        home: root,
    };
    f.app.request("settings.patch", r#"{"proxy":{"on":true,"proxy":"export https_proxy=http://127.0.0.1:3999 PATH=/invalid"}}"#).unwrap();
    f.installers();
    f.first_install();
    f.discovered_root();
    f.versions();
    f.runtime_guard();
    f.terminal_guards();
    f.inherited_runtime_guard();
    f.app.shutdown().unwrap();
}

/// Use existing managers with private, disposable copies of an official
/// prebuilt executable. No package install, shell setup or build commands.
#[test]
#[ignore = "requires fnm, nvm.sh and an official 22.14.0 Node executable"]
fn private_manager_defaults() {
    const REAL: &str = "FLYENV_NODE_MANAGER_PROFILE";
    if let Some(base) = env::var_os(REAL) {
        let home = Path::new(&base);
        assert!(
            home.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("node-real-")
        );
        assert_eq!(home.parent(), Some(Path::new("/private/tmp")));
        assert_eq!(env::current_dir().unwrap(), home);
        for (key, path) in [
            ("HOME", home.to_owned()),
            ("FNM_DIR", home.join("fnm")),
            ("NVM_DIR", home.join("nvm")),
        ] {
            assert_eq!(env::var_os(key).unwrap(), path);
        }
        let f = Fixture {
            app: AppContext::open(home.join("data")).unwrap(),
            home,
        };
        for tool in ["fnm", "nvm"] {
            let query = json!({"tool":tool});
            let status = f.call(STATUS, &query);
            eprintln!("{tool} initial {status}");
            assert_eq!(status["versions"], json!(["22.14.0"]));
            f.run(&request(tool, "default", "22.14.0"), 0);
            let selected = f.call(STATUS, &query);
            eprintln!("{tool} selected {selected}");
            assert_eq!(selected["current"], "22.14.0");
        }
        f.app.shutdown().unwrap();
        fs::write(home.join("passed"), "ok").unwrap();
        return;
    }
    let temp = tempfile::Builder::new()
        .prefix("node-real-")
        .tempdir_in("/private/tmp")
        .unwrap();
    let home = temp.path();
    let path = |key: &str| {
        Path::new(&env::var_os(key).unwrap())
            .canonicalize()
            .unwrap()
    };
    let node = path("FLYENV_TEST_NODE_BIN");
    let nvm = path("FLYENV_TEST_NVM_SCRIPT");
    let fnm = path("FLYENV_TEST_FNM_BIN");
    fs::create_dir(home.join("tools")).unwrap();
    std::os::unix::fs::symlink(fnm, home.join("tools/fnm")).unwrap();
    for dir in [
        "fnm/node-versions/v22.14.0/installation/bin",
        "nvm/versions/node/v22.14.0/bin",
    ] {
        let dir = home.join(dir);
        fs::create_dir_all(&dir).unwrap();
        fs::copy(&node, dir.join("node")).unwrap();
    }
    fs::copy(nvm, home.join("nvm/nvm.sh")).unwrap();
    let result = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "private_manager_defaults",
            "--ignored",
            "--nocapture",
        ])
        .env_clear()
        .current_dir(home)
        .env(REAL, home)
        .env("HOME", home)
        .env("TMPDIR", home)
        .env("XDG_RUNTIME_DIR", home)
        .env("XDG_DATA_HOME", home)
        .env("XDG_CACHE_HOME", home)
        .env("FNM_DIR", home.join("fnm"))
        .env("NVM_DIR", home.join("nvm"))
        .env("FLYENV_POC_HOME", home.join("data"))
        .env("FLYENV_DATA_ROOT", home.join("legacy"))
        .env(
            "PATH",
            format!("{}/tools:/usr/bin:/bin:/usr/sbin:/sbin", home.display()),
        )
        .status()
        .unwrap();
    assert!(result.success() && home.join("passed").is_file());
}
