//! macOS project templates through AppContext, native directory grants and a
//! real managed PTY. Private command fixtures cover every template. The only
//! opt-in real command is offline Go module initialization, without a build.
#![cfg(target_os = "macos")]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

const CHILD: &str = "FLYENV_TEST_LANGUAGE_CREATE";
const TEST: &str = "language_templates_use_the_selected_runtime_and_own_the_pty";
const TOOLS: &str = "npm npx sleep nest pip django-admin streamlit craft curl sh uv cookiecutter \
                    wagtail sanic reflex litestar mezzanine-project pdm go";

// Version probes also run during discovery with an empty environment.
// No shell input from curl is ever evaluated. Record package argv verbatim,
// and make GOPATH independent of PATH so the Go dispatch is observable.
const TOOL: &str = r#"#!/bin/sh
set -eu
cmd=${0##*/}
case "$cmd $*" in
  'node -v') echo 'v24.14.0'; exit 0 ;;
  'python --version') echo 'Python 3.13.3'; exit 0 ;;
  'go version') echo 'go version go1.24.1 darwin/arm64'; exit 0 ;;
esac
work=$(pwd -P)
case "$work" in "$HOME/sites/"*) ;; *) exit 70 ;; esac
case "$work" in
  */my-flask-app) work=${work%/*}; [ "$cmd $*" = 'pip install Flask' ] || exit 71 ;;
  *) [ "$cmd $*" != 'pip install Flask' ] || exit 72 ;;
esac
IFS= read -r expected < "$work/path"
[ "$PATH" = "$expected" ] || exit 73
[ "$https_proxy" = 'http://127.0.0.1:3999' ] || exit 74
case "$PATH" in
  "$HOME/node pack/bin:"*)
    [ "$npm_config_prefix" = "$HOME/node pack/bin" ] || exit 75
    [ "$npm_config_cache" = "$HOME/.npm" ] || exit 76 ;;
  *)
    [ "$npm_config_prefix" = inherited-prefix ] || exit 77
    [ "$npm_config_cache" = inherited-cache ] || exit 78 ;;
esac
# The selected directory must actually supply the companion tools.
case "$cmd:$PATH" in
  npm:"$HOME/node pack/bin:"*|npx:"$HOME/node pack/bin:"*|nest:"$HOME/node pack/bin:"*|\
  pip:"$HOME/python pack/bin:"*|django-admin:"$HOME/python pack/bin:"*|go:"$HOME/golang pack/bin:"*)
    [ "$0" = "${PATH%%:*}/$cmd" ] || exit 84 ;;
esac
case "$cmd" in
  sh) IFS= read -r value && [ "$value" = inert ] || exit 79 ;;
  curl) [ -t 0 ] || exit 80 ;;
  go) ;;
  *) [ -t 0 ] && [ -t 1 ] || exit 81 ;;
esac
printf '%s' "$cmd" >> "$work/calls"
for arg in "$@"; do printf '\t%s' "$arg" >> "$work/calls"; done
printf '\n' >> "$work/calls"
case "$cmd $*" in
  'curl -LsSf https://astral.sh/uv/install.sh') echo inert ;;
  'go env GOPATH')
    echo "$HOME/Go Path"
    [ ! -f "$work/fail-GOPATH" ] || exit 19 ;;
  'streamlit hello') [ -s app.py ] || exit 82 ;;
esac
# Failed downloads still emit an apparently valid installer body.
if [ -f "$work/fail-$cmd" ]; then exit 19; fi
if [ -f "$work/wait-$cmd" ]; then
  echo "waiting $cmd"
  IFS= read -r reply
  [ "$reply" = proceed ] || exit 83
fi
"#;

fn install(file: &Path) {
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, TOOL).unwrap();
    fs::set_permissions(file, fs::Permissions::from_mode(0o700)).unwrap();
}

fn seed(root: &Path) {
    fs::create_dir_all(root.join("sites/cdpath/my-flask-app")).unwrap();
    fs::write(
        root.join("startup.bash"),
        "echo invoked >> \"$HOME/bash-env-ran\"\n",
    )
    .unwrap();
    for cmd in TOOLS.split_whitespace() {
        install(&root.join("tools").join(cmd));
    }
    symlink("/bin/mkdir", root.join("tools/mkdir")).unwrap();
    for cmd in ["goctl", "buffalo", "hugo", "cobra-cli"] {
        install(&root.join("Go Path/bin").join(cmd));
    }
    for bin in [
        "node pack/bin/node",
        "node pack/bin/npm",
        "node pack/bin/npx",
        "node pack/bin/nest",
        "python pack/bin/pip",
        "python pack/bin/django-admin",
        "python pack/bin/python",
        "golang pack/bin/go",
        "golang pack/bin/gofmt",
    ] {
        install(&root.join(bin));
    }
}

// Fixed expectations independent of the executable recipes, from the three
// Host/CreateProject version tables in c39c72d. Tabs delimit real arguments.
const NODE: &[(&str, &str)] = &[
    ("Next.js", "npx create-next-app@latest"),
    ("Remix", "npx create-remix"),
    ("Gatsby", "npx create-gatsby"),
    ("Expo", "npm exec create-expo-app"),
    ("Vue", "npm create vue@latest"),
    ("VitePress", "npm add -D vitepress\nnpx vitepress init"),
    ("NestJS", "npm i -g @nestjs/cli\nsleep 1.5\nnest new"),
    ("Nuxt", "npx nuxi@latest init"),
    ("Svelte", "npm create sv@latest"),
    ("Astro", "npm create astro@latest"),
    ("Hono", "npm create hono@latest"),
    ("Solid", "npm create solid@latest"),
    ("Fastify", "npm init fastify"),
];
const PYTHON: &[(&str, &str)] = &[
    (
        "FastAPI",
        "pip install fastapi\nnpx degit fastapi/full-stack-fastapi-template my-fastapi-app",
    ),
    (
        "Django",
        "pip install django\ndjango-admin startproject mysite",
    ),
    ("Flask", "pip install Flask"),
    ("Streamlit", "pip install streamlit\nstreamlit hello"),
    ("Masonite", "pip install masonite-cli\ncraft new project"),
    (
        "uv (Modern Manager)",
        "curl -LsSf https://astral.sh/uv/install.sh\nsh\nuv init",
    ),
    (
        "Cookiecutter-Django",
        "pip install cookiecutter\ncookiecutter https://github.com/cookiecutter/cookiecutter-django",
    ),
    ("Wagtail", "pip install wagtail\nwagtail start mysite"),
    ("Sanic", "pip install sanic\nsanic myapp"),
    ("Pynecone (Reflex)", "pip install reflex\nreflex init"),
    (
        "Litestar",
        "pip install litestar\nlitestar create my-litestar-app",
    ),
    (
        "Mezzanine",
        "pip install mezzanine\nmezzanine-project my-mezzanine-site",
    ),
    ("PDM", "pip install pdm\npdm init"),
];
const GO: &[(&str, &str)] = &[
    ("Go (Standard)", "go mod init my-module"),
    ("Gin", "go mod init myapp\ngo get github.com/gin-gonic/gin"),
    (
        "Echo",
        "go mod init myapp\ngo get github.com/labstack/echo/v4",
    ),
    (
        "Fiber",
        "go mod init myapp\ngo get github.com/gofiber/fiber/v2",
    ),
    (
        "Iris",
        "go mod init myapp\ngo get github.com/kataras/iris/v12",
    ),
    ("GoFrame", "go mod init myapp\ngo get github.com/gogf/gf/v2"),
    (
        "Go-Zero",
        "go install github.com/zeromicro/go-zero/tools/goctl@latest\ngo env GOPATH\ngoctl api new demo",
    ),
    (
        "Buffalo",
        "go install github.com/gobuffalo/cli/cmd/buffalo@latest\ngo env GOPATH\nbuffalo new myapp",
    ),
    (
        "Hugo (Static)",
        "go install github.com/gohugoio/hugo@latest\ngo env GOPATH\nhugo new site my-hugo-site",
    ),
    (
        "Cobra (CLI)",
        "go install github.com/spf13/cobra-cli@latest\ngo mod init myapp\ngo env GOPATH\ncobra-cli init",
    ),
];

struct Fixture<'a> {
    app: &'a AppContext,
    root: &'a Path,
    module: &'a str,
    bin: PathBuf,
}

impl<'a> Fixture<'a> {
    fn new(app: &'a AppContext, root: &'a Path, module: &'a str, name: &str) -> Self {
        let base = root.join(format!("{module} pack"));
        let bin = base.join("bin").join(name);
        Self::discover(app, root, module, bin)
    }

    fn discover(app: &'a AppContext, root: &'a Path, module: &'a str, bin: PathBuf) -> Self {
        let base = bin.parent().unwrap().parent().unwrap().to_owned();
        let f = Self {
            app,
            root,
            module,
            bin,
        };
        let reply = f.call(
            "application.installed",
            json!({"mode":"refresh","targets":[{"module":module,"dirs":[base]}]}),
        );
        assert!(
            reply[0]["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|item| item["bin"] == json!(f.bin)),
            "{reply}"
        );
        f
    }

    fn call(&self, route: &str, args: Value) -> Value {
        let result = self
            .app
            .request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route} {args}: {e}"));
        serde_json::from_str(&result).unwrap()
    }

    fn create(&self, args: &Value) -> Value {
        self.call(&format!("{}.ext.createProject", self.module), args.clone())
    }

    fn reject(&self, args: &Value) {
        let route = format!("{}.ext.createProject", self.module);
        assert!(
            self.app.request(&route, &args.to_string()).is_err(),
            "{route} {args}"
        );
    }

    fn cannot_reveal(&self, dir: &Path) {
        let route = format!("{}.ext.openCreatedProject", self.module);
        assert!(
            self.app
                .request(&route, &json!({"dir":dir}).to_string())
                .is_err()
        );
    }

    fn site(&self, label: &str, framework: &str, bin: &str) -> (PathBuf, Value) {
        let dir = self
            .root
            .join("sites")
            .join(format!("{} {label} '$HOME' &", self.module));
        fs::create_dir(&dir).unwrap();
        assert_eq!(
            self.app
                .picked_creation_directory(self.module, &dir)
                .unwrap(),
            dir
        );
        let path = if bin.is_empty() {
            self.root.join("tools").display().to_string()
        } else {
            format!(
                "{}:{}",
                self.bin.parent().unwrap().display(),
                self.root.join("tools").display()
            )
        };
        fs::write(dir.join("path"), format!("{path}\n")).unwrap();
        let req = json!({"dir":dir,"framework":framework,"version":"*","bin":bin,"confirmed":true,
                "cols":80,"rows":24,"resumeOnly":false});
        (dir, req)
    }

    fn wait(&self, id: &Value, ready: impl Fn(&Value) -> bool) -> Value {
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            let batch = self.call("terminal.read", json!({"id":id}));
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
        let closed = self.call("terminal.close", json!({"id":id}));
        assert_eq!(closed["code"], end["code"]);
        assert!(
            end["error"].is_null() && end["postprocessError"].is_null(),
            "{end}"
        );
        end
    }

    fn run(&self, args: &Value, code: u32) {
        let opened = self.create(args);
        assert_eq!(opened["resumed"], false);
        let end = self.finish(&opened["id"]);
        assert_eq!(end["code"], code, "{args} {end}");
        assert_eq!(end["canceled"], false);
    }

    fn calls(dir: &Path, expected: &str) {
        assert_eq!(
            fs::read_to_string(dir.join("calls")).unwrap(),
            format!("{}\n", expected.replace(' ', "\t")),
            "{}",
            dir.display()
        );
    }

    fn templates(&self, cases: &[(&str, &str)], source: &str) {
        let catalog: Value = serde_json::from_str(source).unwrap();
        assert_eq!(catalog.as_object().unwrap().len(), cases.len());
        for (framework, expected) in cases {
            let (dir, req) = self.site(framework, framework, self.bin.to_str().unwrap());
            self.run(&req, 0);
            Self::calls(&dir, expected);
            for step in catalog[framework]["steps"].as_array().unwrap() {
                if let Some(file) = step["file"].as_str() {
                    let bytes = fs::read_to_string(dir.join(file)).unwrap();
                    assert_eq!(bytes, step["contents"].as_str().unwrap());
                    if *framework == "Gin" {
                        assert!(bytes.contains(r#"r.GET("/ping", func(c *gin.Context)"#));
                    }
                    if *framework == "Streamlit" {
                        assert_eq!(bytes, "import streamlit as st\nst.write('Hello World')\n");
                    }
                }
            }
        }
        let (name, expected) = cases[0];
        let (dir, req) = self.site("environment", name, "");
        self.run(&req, 0);
        Self::calls(&dir, expected);
        println!(
            "{}: {} named templates and environment branch passed",
            self.module,
            cases.len()
        );
    }

    fn admission(&self, framework: &str) {
        let (dir, req) = self.site("reject", framework, self.bin.to_str().unwrap());
        self.cannot_reveal(&dir);
        for (field, value) in [
            ("framework", json!("unknown")),
            ("version", json!("2.*")),
            ("confirmed", json!(false)),
            ("cols", json!(0)),
            ("resumeOnly", json!(true)),
            ("bin", json!(self.root.join("tools/npx"))),
            ("command", json!("echo untrusted")),
        ] {
            let mut forged = req.clone();
            forged[field] = value;
            self.reject(&forged);
        }
        assert!(!dir.join("calls").exists());
        fs::rename(&dir, dir.with_extension("original")).unwrap();
        fs::create_dir(&dir).unwrap();
        self.reject(&req);
        assert!(!dir.join("calls").exists());
        let (dir, req) = self.site("changed runtime", framework, self.bin.to_str().unwrap());
        // An untrusted replacement may print the same version. It must be
        // rejected before even the version probe can execute its contents.
        fs::rename(&self.bin, self.bin.with_extension("original")).unwrap();
        install(&self.bin);
        let replacement = TOOL.replacen(
            "#!/bin/sh",
            r#"#!/bin/sh
echo called >> "${0%/*}/probe-ran""#,
            1,
        );
        fs::write(&self.bin, replacement).unwrap();
        self.reject(&req);
        assert!(!self.bin.with_file_name("probe-ran").exists());
        fs::write(&self.bin, "#!/bin/sh\necho 'unrecognized version'\n").unwrap();
        self.reject(&req);
        assert!(!dir.join("calls").exists());
    }

    fn failed_step(&self, framework: &str, tool: &str, expected: &str) {
        let (dir, req) = self.site(&format!("fail {tool}"), framework, "");
        fs::write(dir.join(format!("fail-{tool}")), "").unwrap();
        self.run(&req, 19);
        Self::calls(&dir, expected);
        self.cannot_reveal(&dir);
        assert!(!dir.join("app.py").exists() && !dir.join("main.go").exists());
    }

    fn pause(&self, dir: &Path, req: &Value, tool: &str) -> Value {
        fs::write(dir.join(format!("wait-{tool}")), "").unwrap();
        let opened = self.create(req);
        let id = &opened["id"];
        let marker = format!("waiting {tool}");
        self.wait(id, |b| b["data"].as_str().unwrap().contains(&marker));
        id.clone()
    }

    fn reattach(&self) {
        for action in ["resume", "cancel"] {
            let (dir, mut req) = self.site(action, "VitePress", "");
            let id = self.pause(&dir, &req, "npm");
            let opened = self.create(&req);
            assert!(opened["id"] == id && opened["resumed"] == true);
            req["resumeOnly"] = json!(true);
            let rejoined = self.create(&req);
            assert!(rejoined["id"] == id && rejoined["resumed"] == true);
            let mut other = req.clone();
            other["framework"] = json!("NestJS");
            self.reject(&other);
            self.call("terminal.resize", json!({"id":id,"cols":120,"rows":36}));
            let input = if action == "cancel" {
                "\x03"
            } else {
                "proceed\n"
            };
            self.call("terminal.write", json!({"id":id,"data":input}));
            let end = self.finish(&id);
            if action == "cancel" {
                assert_eq!(end["canceled"], true, "{end}");
                Self::calls(&dir, "npm add -D vitepress");
                self.cannot_reveal(&dir);
            } else {
                assert_eq!(end["code"], 0, "{end}");
                Self::calls(&dir, "npm add -D vitepress\nnpx vitepress init");
            }
            self.reject(&req);
        }
    }

    fn cancel_flask(&self) {
        let (dir, mut req) = self.site("cancel", "Flask", self.bin.to_str().unwrap());
        let id = self.pause(&dir, &req, "pip");
        assert!(dir.join("my-flask-app").is_dir());
        req["resumeOnly"] = json!(true);
        assert_eq!(self.create(&req)["id"], id);
        self.call("terminal.write", json!({"id":id,"data":"\x03"}));
        let end = self.finish(&id);
        assert_eq!(end["canceled"], true, "{end}");
        Self::calls(&dir, "pip install Flask");
        self.cannot_reveal(&dir);
        self.reject(&req);
    }

    fn protect_file(&self, framework: &str, file: &str, tool: &str) {
        let (dir, req) = self.site("existing", framework, "");
        let output = dir.join(file);
        fs::write(&output, "original").unwrap();
        self.reject(&req);
        assert_eq!(fs::read_to_string(&output).unwrap(), "original");
        fs::remove_file(&output).unwrap();
        let outside = self.root.join(format!("outside-{file}"));
        symlink(&outside, &output).unwrap();
        self.reject(&req);
        assert!(!outside.exists() && !dir.join("calls").exists());
        let (dir, req) = self.site("late", framework, "");
        let id = self.pause(&dir, &req, tool);
        let output = dir.join(file);
        fs::write(&output, "late").unwrap();
        self.call("terminal.write", json!({"id":id,"data":"proceed\n"}));
        let end = self.finish(&id);
        assert_eq!(end["code"], 1, "{end}");
        self.cannot_reveal(&dir);
        assert_eq!(fs::read_to_string(output).unwrap(), "late");
        if file == "app.py" {
            Self::calls(&dir, "pip install streamlit");
        }
    }
}

fn exercise(root: &Path) {
    seed(root);
    let app = AppContext::open(root.join("data")).unwrap();
    app.request(
        "settings.patch",
        r#"{"proxy":{"on":true,"proxy":"export https_proxy=http://127.0.0.1:3999 PATH=/invalid"}}"#,
    )
    .unwrap();
    let node = Fixture::new(&app, root, "node", "node");
    let py = Fixture::new(&app, root, "python", "python");
    let go = Fixture::new(&app, root, "golang", "go");
    node.templates(NODE, include_str!("../../../contracts/node-templates.json"));
    py.templates(
        PYTHON,
        include_str!("../../../contracts/python-templates.json"),
    );
    go.templates(GO, include_str!("../../../contracts/golang-templates.json"));
    assert!(!root.join("bash-env-ran").exists());
    assert_eq!(
        fs::read_dir(root.join("sites/cdpath/my-flask-app"))
            .unwrap()
            .count(),
        0
    );
    node.reattach();
    py.cancel_flask();
    let (dir, req) = py.site("read-only", "Flask", "");
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o500)).unwrap();
    let result = py.finish(&py.create(&req)["id"]);
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    assert_ne!(result["code"], 0);
    assert!(!dir.join("my-flask-app").exists() && !dir.join("calls").exists());
    py.cannot_reveal(&dir);
    py.failed_step(
        "uv (Modern Manager)",
        "curl",
        "curl -LsSf https://astral.sh/uv/install.sh",
    );
    go.failed_step(
        "Go-Zero",
        "GOPATH",
        "go install github.com/zeromicro/go-zero/tools/goctl@latest\ngo env GOPATH",
    );
    node.failed_step("VitePress", "npm", "npm add -D vitepress");
    py.failed_step("Streamlit", "pip", "pip install streamlit");
    go.failed_step("Gin", "go", "go mod init myapp");
    py.protect_file("Streamlit", "app.py", "pip");
    go.protect_file("Go (Standard)", "main.go", "go");
    for (f, framework) in [(&node, "Vue"), (&py, "Django"), (&go, "Gin")] {
        f.admission(framework);
        let data = f.call(&format!("{}.ext.projects", f.module), json!({}));
        assert_eq!(data["items"], json!([]));
    }
    app.shutdown().unwrap();
}

#[test]
fn language_templates_use_the_selected_runtime_and_own_the_pty() {
    if let Some(value) = env::var_os(CHILD) {
        let root = Path::new(&value);
        assert_eq!(root.parent(), Some(Path::new("/private/tmp")));
        assert!(
            root.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("flyenv-template-")
        );
        assert_eq!(env::current_dir().unwrap(), root);
        for key in ["HOME", "TMPDIR", "ZDOTDIR"] {
            assert_eq!(env::var_os(key).as_deref(), Some(root.as_os_str()));
        }
        assert_eq!(
            env::var_os("PATH"),
            Some(root.join("tools").into_os_string())
        );
        assert_eq!(fs::read_dir(root).unwrap().count(), 0);
        exercise(root);
        return;
    }
    let tmp = tempfile::Builder::new()
        .prefix("flyenv-template-")
        .tempdir_in("/tmp")
        .unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let status = Command::new(env::current_exe().unwrap())
        .args(["--exact", TEST, "--nocapture"])
        .env_clear()
        .current_dir(&root)
        .env(CHILD, &root)
        .env("HOME", &root)
        .env("ZDOTDIR", &root)
        .env("TMPDIR", &root)
        .env("PATH", root.join("tools"))
        .env("BASH_ENV", root.join("startup.bash"))
        .env("CDPATH", root.join("sites/cdpath"))
        .env("npm_config_prefix", "inherited-prefix")
        .env("npm_config_cache", "inherited-cache")
        .env("https_proxy", "http://127.0.0.1:3128")
        .env("FLYENV_POC_HOME", root.join("data"))
        .env("FLYENV_DATA_ROOT", root.join("data"))
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
#[ignore = "set FLYENV_TEST_GO to the absolute path of a Go binary with adjacent gofmt"]
fn go_standard_initializes_an_offline_module_without_building() {
    const GO_CHILD: &str = "FLYENV_TEST_GO_CREATE_CHILD";
    const NAME: &str = "go_standard_initializes_an_offline_module_without_building";
    let bin = PathBuf::from(env::var_os("FLYENV_TEST_GO").unwrap())
        .canonicalize()
        .unwrap();
    assert_eq!(bin.file_name().unwrap(), "go");
    assert!(bin.with_file_name("gofmt").is_file());

    if let Some(value) = env::var_os(GO_CHILD) {
        let root = Path::new(&value);
        assert_eq!(root.parent(), Some(Path::new("/private/tmp")));
        assert!(
            root.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("flyenv-go-create-")
        );
        assert_eq!(env::current_dir().unwrap(), root);
        for key in ["HOME", "TMPDIR", "ZDOTDIR"] {
            assert_eq!(env::var_os(key).as_deref(), Some(root.as_os_str()));
        }
        for (key, expected) in [
            ("GOTOOLCHAIN", "local"),
            ("GOPROXY", "off"),
            ("GOSUMDB", "off"),
            ("GOENV", "off"),
            ("GOWORK", "off"),
        ] {
            assert_eq!(env::var(key).unwrap(), expected);
        }
        assert_eq!(
            env::var_os("PATH"),
            Some(root.join("tools").into_os_string())
        );
        assert_eq!(fs::read_dir(root).unwrap().count(), 0);
        fs::create_dir(root.join("sites")).unwrap();
        let app = AppContext::open(root.join("data")).unwrap();
        let go = Fixture::discover(&app, root, "golang", bin);
        let (dir, req) = go.site("offline", "Go (Standard)", go.bin.to_str().unwrap());
        go.run(&req, 0);
        let module = fs::read_to_string(dir.join("go.mod")).unwrap();
        assert_eq!(module.lines().next(), Some("module my-module"));
        assert!(module.lines().any(|line| line.starts_with("go 1.")));
        assert_eq!(
            fs::read_to_string(dir.join("main.go")).unwrap(),
            "package main\n\nfunc main() {}\n"
        );
        assert!(!dir.join("go.sum").exists() && !dir.join("my-module").exists());
        assert_eq!(
            go.call("golang.ext.projects", json!({}))["items"],
            json!([])
        );
        app.shutdown().unwrap();
        println!(
            "Verified offline Go (Standard) go.mod and main.go using {}",
            go.bin.display()
        );
        return;
    }
    let tmp = tempfile::Builder::new()
        .prefix("flyenv-go-create-")
        .tempdir_in("/tmp")
        .unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let status = Command::new(env::current_exe().unwrap())
        .args(["--exact", NAME, "--ignored", "--nocapture"])
        .env_clear()
        .current_dir(&root)
        .env(GO_CHILD, &root)
        .env("FLYENV_TEST_GO", bin)
        .env("HOME", &root)
        .env("TMPDIR", &root)
        .env("ZDOTDIR", &root)
        .env("PATH", root.join("tools"))
        .env("GOTOOLCHAIN", "local")
        .env("GOENV", "off")
        .env("GOPROXY", "off")
        .env("GOSUMDB", "off")
        .env("GOWORK", "off")
        .env("GOVCS", "*:off")
        .env("GOPATH", root.join("gopath"))
        .env("GOMODCACHE", root.join("modules"))
        .env("GOCACHE", root.join("cache"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("XDG_CACHE_HOME", root.join("cache"))
        .env("FLYENV_POC_HOME", root.join("data"))
        .env("FLYENV_DATA_ROOT", root.join("data"))
        .status()
        .unwrap();
    assert!(status.success());
}
