"""App.tsx on macOS, two unbound projects and a private loopback npm registry."""
import argparse
from collections import Counter
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from threading import Event, Thread

from native_window import live_window
from node_window import application_environment, show_node_navigation


class Metadata(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def do_GET(self):
        server = self.server
        if self.headers.get("Authorization") or self.path not in server.versions:
            server.unexpected.append(self.path)
            self.send_error(403)
            return
        version = server.versions[self.path]
        server.requests.append(self.path)
        if version == "9.0.0":
            server.waiting.set()
            if not server.resume.wait(14):
                server.unexpected.append("late response timed out")
                return
        if not version:
            self.send_error(403)
            return
        body = json.dumps({"dist-tags": {"latest": version}, "versions": {version: {}}}).encode()
        try:
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
        except (BrokenPipeError, ConnectionResetError):
            if version != "9.0.0":
                raise
        finally:
            if version == "9.0.0":
                server.returned.set()


@contextmanager
def registry():
    with ThreadingHTTPServer(("127.0.0.1", 0), Metadata) as server:
        server.versions = {"/api/express": "5.1.0", "/api/typescript": "5.7.0",
                           "/worker/express": "2.3.4"}
        server.requests, server.unexpected = [], []
        server.waiting, server.resume, server.returned = Event(), Event(), Event()
        thread = Thread(target=server.serve_forever)
        thread.start()
        try:
            yield server
        finally:
            server.resume.set()
            server.shutdown()
            thread.join()


def press(name):
    return f'await app.waitFor("id:{name}")\nawait app.press("id:{name}")\n'


def wait(condition):
    return f'await app.waitUntil(()=>{condition},{{timeout:12000}})\n'


def enabled(name, value=True):
    return f'expect(app.enabled("id:package-{name}")).toBe({json.dumps(value)})\n'


def contains(text):
    return wait(f'app.texts().some(s=>s.includes({json.dumps(text)}))')


def drawer(project):
    return ('await app.scroll("id:project-scroll",940)\n' + press("project-more-" + project)
            + press("project-package-" + project) + contains(f"/{project}/package.json"))


def run(base, lang, out, server):
    zh = lang == "zh"
    root = base / "data"
    (root / "node").mkdir(parents=True)
    (root / "node/initialized").touch()
    show_node_navigation(root)
    (root / "settings.json").write_text(json.dumps(dict(
        locale="zh-CN" if zh else "en", theme="dark" if zh else "light", accent="#409eff")))
    env = application_environment(base, base / "fnm", base / "nvm")
    for key in list(env):
        if key.lower().startswith("npm_") or key.lower().endswith("_proxy") or key in (
                "NODE_OPTIONS", "NODE_AUTH_TOKEN", "PREFIX", "BASH_ENV", "ENV"):
            del env[key]
    origin = f"http://127.0.0.1:{server.server_port}"
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base), NO_PROXY="127.0.0.1",
               npm_config_registry=origin + "/unused/", COREPACK_ENABLE_NETWORK="0", CARGO_NET_OFFLINE="true")
    items = []
    for name in ("api", "worker"):
        path = base / name
        path.mkdir()
        (path / ".npmrc").write_text(f"registry={origin}/{name}/\n")
        (path / "package-lock.json").write_text('{"unchanged":true}\n')
        items.append(dict(id=name, path=str(path), comment="Local API" if name == "api" else "CLI worker",
                          binBin="", binVersion="", binPath="", isService=name == "api", commandType="command",
                          runCommand="node server.js" if name == "api" else "", runFile="", projectPort=3000,
                          additionalProjectPorts=[4000, 5000] if name == "api" else [], configPath=[], logPath=[],
                          pidPath="", isSudo=False, envVarType="none", envVar="", envFile="", runInTerminal=False))
    (root / "node/projects.json").write_text(json.dumps(items))
    # Same visible values and declaration order as lang-projects-adapters.mjs.
    api, worker = (base / name / "package.json" for name in ("api", "worker"))
    source = {"scripts": {"dev": "node server.js", "test": "node --test"},
              "dependencies": {"express": "^4.21.1"}, "devDependencies": {"typescript": "^5.7.0"},
              "private": True, "custom": [{"z": 2, "a": 1}]}
    original = json.dumps(source)
    api.write_text(original)
    worker.write_text(json.dumps({"dependencies": {"express": "^3.0.0"},
                                  "devDependencies": {"express": "~1.0.0"}}))

    def shot(suffix=""):
        target = out / f"{lang}-node-package{suffix}.png"
        return f'await app.wait(260)\nawait app.screenshot({json.dumps(str(target))})\n'

    feedback = wait('app.shows("id:package-message")')
    ready = wait('app.enabled("id:package-check")')
    update = press("package-update") + 'await app.waitFor("id:package-confirm")\n'
    confirm = press("package-confirm")
    with live_window("App.tsx", root, env=env, startup_timeout=900) as steps:
        steps(f'await app.setViewport({900 if zh else 1200},800)\n' + press("nav-node") + drawer("api")
              + contains("^5.1.0") + ready + enabled("update", False)
              + enabled("select-prod-express") + enabled("select-dev-typescript", False)
              + 'await app.hover("text:dependencies")\n' + shot()
              + 'await app.hover("id:package-copy-dev")\n' + shot("-script"))
        assert sorted(server.requests) == ["/api/express", "/api/typescript"]
        server.versions.update({"/api/express": "5.2.0", "/api/typescript": "5.8.0"})
        steps(press("package-check") + contains("^5.2.0") + contains("^5.8.0") + ready
              + press("package-select-all") + press("package-select-dev-typescript")
              + wait('app.accessibility("id:package-select-all")?.checked==="mixed"')
              + enabled("update") + shot("-selected") + update + shot("-confirm")
              + press("package-cancel") + wait('!app.count("id:package-confirm")') + enabled("update"))
        assert api.read_text() == original
        steps(update + confirm + wait('!app.texts().includes("^4.21.1")') + ready
              + contains("^5.2.0") + contains("^5.8.0") + enabled("update", False)
              + enabled("select-prod-express", False) + enabled("select-dev-typescript") + shot("-saved"))
        source["dependencies"]["express"] = "^5.2.0"
        assert api.read_text() == json.dumps(source, indent=2)
        assert Counter(server.requests) == {"/api/express": 2, "/api/typescript": 2}

        # An external edit between selection and confirmation must survive.
        steps(press("package-select-dev-typescript") + update)
        edited = json.dumps(dict(source, external=True))
        api.write_text(edited)
        steps(confirm + contains("package.json changed") + feedback + ready + enabled("update") + shot("-conflict"))
        assert api.read_text() == edited

        # Hold a registry reply across drawer close. Both projects use express.
        server.versions["/api/express"] = "9.0.0"
        steps(press("package-reload") + contains("typescript") + enabled("check", False))
        assert server.waiting.wait(4)
        steps(press("package-back") + wait('!app.count("id:package-back")') + drawer("worker")
              + contains("~2.3.4") + ready)
        server.resume.set()
        assert server.returned.wait(4)
        steps('await app.wait(350)\nexpect(app.texts().includes("^9.0.0")).toBe(false)\n'
              + contains("~2.3.4") + enabled("select-prod-express", False) + enabled("select-dev-express")
              + press("package-select-all") + shot("-duplicate"))
        server.versions["/worker/express"] = None
        steps(press("package-check") + contains("npm registry") + feedback + ready + contains("~2.3.4")
              + enabled("update") + shot("-failed") + update + confirm
              + wait('!app.texts().includes("~1.0.0")') + ready + enabled("update", False))
        assert json.loads(worker.read_text()) == {"dependencies": {"express": "^3.0.0"},
                                                  "devDependencies": {"express": "~2.3.4"}}
        assert api.read_text() == edited
        assert not server.unexpected, server.unexpected
        for path in (api.parent, worker.parent):
            assert (path / "package-lock.json").read_text() == '{"unchanged":true}\n'
            assert not (path / "node_modules").exists()
    print(lang, "local metadata, refresh, selected write, conflict, close, duplicate and failure passed", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--lang", choices=["en", "zh"])
    args = parser.parse_args()
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    for language in ([args.lang] if args.lang else ["en", "zh"]):
        with TemporaryDirectory(prefix="node-updates-", dir="/private/tmp") as tmp, registry() as local:
            run(Path(tmp).resolve(), language, output, local)
