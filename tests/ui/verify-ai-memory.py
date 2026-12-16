"""AI Memory AppKit parity. Build flyenv-plugin-worker first. No package code or MCP client is run."""
import argparse
from contextlib import contextmanager
from hashlib import sha256
import json
import os
from pathlib import Path
import secrets
import select
import shutil
import struct
import subprocess
import sys
import tempfile
from uuid import uuid4

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tests/ui"))
from native_window import live_window
from node_window import application_environment

MANIFEST = ROOT / "crates/application/src/plugins/ai-memory.json"
APPEARANCES = (("en", "en", "light", 1200), ("zh", "zh-CN", "dark", 900))
# Same public content as tests/parity/ai-memory-window/adapters.mjs. The real worker
# assigns record and project IDs, timestamps, receipts and paths inside this private root.
KINDS = ("preference", "fact", "event", "procedure", "project_state", "decision", "observation", "note")
TITLES = ("Review language", "Project layout", "Release rehearsal", "Refresh the index",
          "Deployment notes", "Local storage", "Query profile", "Reading list")
BODY = "### Local notes\n\nReview **project** data before sharing.\n\n- Scope\n- Source\n\n`sample.md`"
MANUAL = {"title": "First manual memory", "summary": "Saved from the actual form",
          "content": "A complete user-created memory"}


def setup(base, locale, theme):
    home = base / "data"
    home.mkdir(mode=0o700)
    # The live registry is assembled at runtime; navigation.ts alone is empty.
    # Isolate the same single sidebar entry as the original Electron harness.
    inventory = json.loads((ROOT / "docs/v1/INVENTORY.json").read_text())["entries"]
    visible = {r["id"].split(".", 1)[1]: False for r in inventory if r["id"].startswith("module.")}
    visible["ai-memory"] = True
    (home / "module-visibility.json").write_text(json.dumps({"showItem": visible, "onboardingVersion": 1}))
    (home / "settings.json").write_text(json.dumps({
        "locale": locale, "theme": theme, "accent": "#409eff",
        "editorConfig": {"theme": "vs-dark", "fontSize": 16, "lineHeight": 2},
    }))
    # Match the preview's loopback URL. A blank token would generate a random
    # credential and expose it in snippet screenshots. Never start the server.
    config = home / "mcp.json"
    config.write_text(json.dumps(dict(host="127.0.0.1", port=16181, token="example-only-not-a-live-token",
                                      enabledTools=[], allowRemote=False, autoStart=False,
                                      independentService=False, maskSecrets=False)))
    config.chmod(0o600)
    raw = MANIFEST.read_bytes()
    metadata = json.loads(raw)
    key, version = metadata["id"], metadata["version"]
    assert (key, version) == ("ai-memory", "0.1.5")
    package = home / "plugins" / key / version
    for name in ("render", "fork"):
        assert metadata["entry"][name] == f"{name}/index.mjs"
        (package / name).mkdir(parents=True)
        (package / name / "index.mjs").touch(mode=0o600)
    (package / "plugin.json").write_bytes(raw)
    secret = secrets.token_hex(32)
    (home / ".plugin-install-secret").write_text(secret)
    (home / ".plugin-install-secret").chmod(0o600)
    token = sha256(f"{secret}:{key}:{version}:".encode() + raw).hexdigest()
    state = home / "plugins.json"
    state.write_text(json.dumps({"version": 2, "sources": [], "plugins": {key: {
        "activeVersion": version, "installToken": token, "source": "official", "enabled": True,
    }}}))
    state.chmod(0o600)
    (home / "plugin-data/ai-memory").mkdir(mode=0o700, parents=True)
    return home


@contextmanager
def owner(binary, home):
    root = home / "plugin-data/ai-memory"
    with subprocess.Popen([binary], cwd=home, env={}, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          text=True, encoding="utf8") as child:
        serial = 0

        def request(method, args):
            nonlocal serial
            serial += 1
            child.stdin.write(json.dumps({"id": serial, "method": method, "args": args}) + "\n")
            child.stdin.flush()
            if not select.select([child.stdout], [], [], 15)[0]:
                raise TimeoutError(method)
            answer = json.loads(child.stdout.readline())
            assert answer["id"] == serial and "error" not in answer, (method, answer.get("error"))
            return answer["result"]

        def call(method, *args):
            result = request(method, args)
            assert result["outcome"] == "success", (method, result.get("error_code"))
            return result["data"]

        try:
            assert request("initialize", {"pluginId": "ai-memory", "moduleId": "ai-memory",
                           "dataRoot": str(root), "installGeneration": str(uuid4()),
                           "workerGeneration": str(uuid4())}) is True
            assert call("runtimeInfo")["dataRoot"] == str(root)
            yield call
            assert request("close", []) is True
            assert child.wait(5) == 0
        finally:
            if child.poll() is None:
                child.kill()


def draft(i):
    common = {"scope": "global", "status": "active", "request_id": f"00000000-0000-4000-8000-{i+1:012d}"}
    if i == 24:
        return dict(common, **MANUAL, topic=MANUAL["title"], type="note", tags=[], pinned=False,
                    source={"kind": "user_statement", "agent": "FlyEnv UI", "description": "Manual entry"})
    return dict(common, type=KINDS[i % 8], topic="Orchard", pinned=i == 0,
                title=TITLES[i % 8] + (f" · {i//8+1}" if i >= 8 else ""),
                summary="Keep the test workspace separate from the live project.",
                tags=["project", "workspace" if i % 2 else "review"], content=BODY,
                source={"kind": "document", "agent": "Preview", "description": "Local fixture"})


def rows(call, *queries):
    return call("universe", {"scope": "global", "queries": queries})["results"]


def seed(binary, home, *, simulate_manual=False):
    projects = home.parent / "Projects"
    child = projects / "Orchard/tools"
    child.mkdir(parents=True)
    (projects / "Atlas").mkdir()
    with owner(binary, home) as call:
        if simulate_manual:
            assert not rows(call)
            call("store", draft(24))
        manual, = rows(call)
        saved = call("get", {"scope": "global", "id": manual["id"]})
        assert all(saved[k] == v for k, v in MANUAL.items())
        ids = {i: call("store", draft(i))["id"] for i in reversed(range(24))}
        for name in ("Orchard", "Atlas"):
            for i in (3, 2, 1, 0, 24):
                call("store", dict(draft(i), scope="project", project_path=str(projects / name),
                                   request_id=str(uuid4())))
    # Keep the registry and private records, remove only our empty fixture directory.
    (projects / "Atlas").rmdir()
    with owner(binary, home) as call:
        found = rows(call)
        assert len(found) == 25 and found[0]["id"] == ids[0]
        assert len(rows(call, "Release")) == 3
        assert call("get", {"scope": "global", "id": ids[0]})["content"] == BODY
        registered = call("listProjects")
        assert {p["name"]: p["path_status"] for p in registered} == {"Orchard": "available", "Atlas": "missing"}
        for project in registered:
            assert len(call("universeForProject", project["projectId"], {"queries": []})["results"]) == 5
        path = call("universe", {"scope": "project", "project_path": str(child), "queries": []})
        assert path["unregistered"] and path["project_candidates"][0]["name"] == "Orchard"
        inspection = call("inspectRecovery")
        assert inspection["primary"]["status"] == inspection["previous"]["status"] == "valid"
    return ids[0], child


def wait(key):
    return f'await app.waitFor({json.dumps("id:" + key)})\n'


def until(condition):
    return f"await app.waitUntil(() => {condition}, {{timeout:15000}})\n"


def press(key):
    return wait(key) + f'await app.press({json.dumps("id:" + key)})\n'


def text(value):
    return until(f"app.texts().some(s=>s.includes({json.dumps(value)}))")


def input_text(key, value):
    return wait(key) + f'await app.type("id:{key}",{json.dumps(str(value))})\n'


def ready():
    return wait("memory-refresh") + until('app.enabled("id:memory-refresh")')


def hits(n):
    return ready() + until('app.texts().some((s,i,labels)=>'
                           f'["All types","全部类型"].includes(s) && labels[i+1]==="{n}")'
                           ' && !app.shows("id:memory-connect-empty")')


def environment(base, binary):
    env = application_environment(base, base / "fnm", base / "nvm")
    for key in list(env):
        if key.startswith(("FLYENV_PLUGIN_", "FLYENV_MCP_", "FLYENV_AI_", "XDG_")) or key.lower() in (
                "http_proxy", "https_proxy", "all_proxy", "codex_home", "claude_config_dir"):
            del env[key]
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base), ZDOTDIR=str(base), TZ="Asia/Shanghai",
               FLYENV_PLUGIN_WORKER_BIN=str(binary), FLYENV_PLUGIN_REGISTRY_URL="http://127.0.0.1:1/unused",
               NO_PROXY="127.0.0.1,localhost", no_proxy="127.0.0.1,localhost")
    return env


def run(base, output, binary, appearance, focused=None):
    language, locale, theme, width = appearance
    english = language == "en"
    home = setup(base, locale, theme)
    env = environment(base, binary)
    original_config = (home / "mcp.json").read_bytes()
    states = []

    def shot(name):
        if not output:
            return ""
        target = base / f"{language}-{width}-{theme}-ai-memory-{name}.png"
        states.append((name, target))
        return f'await app.wait(380)\nawait app.screenshot({json.dumps(str(target))})\n'

    def align(scroll, anchor, y):
        # Equivalent of the original scrollIntoView for the active section.
        return (wait(anchor) + 'await app.wait(250)\n'
                + f'await app.scroll("id:{scroll}", Math.round(app.layout("id:{anchor}").y - {y}))\n')

    def menu(title, capture=False):
        return (press("memory-scope") + text(title) + (shot("scopes") if capture else "")
                + f'await app.press({json.dumps("text:" + title)})\n')

    def start():
        return (f"await app.setViewport({width},800)\n" + press("nav-ai-memory")
                + wait("ai-memory-page") + wait("memory-neural-scene") + ready())

    def window():
        return live_window("App.tsx", home, env=env, startup_timeout=1200)

    def connect_preview(step):
        # Only local previews. Never activate service, install or copy.
        step(press("tab-connect") + wait("memory-client-generic") + shot("connect")
             + press("memory-client-generic") + text("127.0.0.1:16181"))
        for mode in ("http", "stdio"):
            if mode == "stdio":
                step(press("memory-connect-stdio") + text("flyenv-mcp-stdio.mjs"))
            # The narrower window stacks the preview below the client list.
            # Center the config section after its asynchronously loaded text settles.
            step(wait("memory-copy-config") + until('app.enabled("id:memory-copy-config")')
                 + 'await app.wait(450)\n'
                 + 'const box = () => app.layout("id:memory-copy-config")\n'
                 + f'const target = {285 if mode == "http" else 218}\n'
                 + 'for (let i=0; i<3; ++i) {\n'
                   '  const dy = Math.round(box().y-target)\n'
                   '  if (Math.abs(dy)<118) break\n'
                   '  await app.scroll("id:memory-connect-scroll",Math.round(dy*0.6))\n'
                   '  await app.wait(400)\n'
                   '}\n'
                   'expect(box().y).toBeGreaterThan(78)\n'
                   'expect(box().y).toBeLessThan(435)\n'
                 + shot(mode))
        step('await app.scroll("id:memory-connect-scroll",1200)\n' + press("memory-connect-advanced")
             + wait("memory-connect-project") + 'await app.scroll("id:memory-connect-scroll",600)\n'
             + shot("connect-project"))

    def calls_preview(step):
        # The empty table can coexist with an error banner. Require a clean
        # initial diagnostics read and another one after the explicit refresh.
        clean = (wait("memory-calls-empty") + 'await app.wait(500)\n'
                 + 'expect(app.shows("id:memory-calls-error")).toBe(false)\n')
        step(press("tab-calls") + clean + press("memory-calls-refresh") + clean + shot("calls-empty"))

    if focused:
        if focused == "preview":
            seed(binary, home, simulate_manual=True)
        with window() as step:
            step(start() + press("memory-motion"))
            if focused == "preview":
                connect_preview(step)
            calls_preview(step)
        assert (home / "mcp.json").read_bytes() == original_config
        if output:
            publish(states, output, width)
        print(f"{language} {width}x800 {theme}: {focused} checks passed", flush=True)
        return

    # Release the app's exclusive data lease before the worker prepares bulk records.
    with window() as step:
        step(start() + wait("memory-connect-empty") + shot("empty") + press("memory-motion")
             + press("memory-new") + wait("memory-editor") + shot("new") + press("memory-save")
             + wait("memory-validation") + shot("required"))
        step("".join(input_text("memory-" + k, v) for k, v in MANUAL.items())
             + press("memory-save") + until('!app.shows("id:memory-editor")') + hits(1))
    first, child = seed(binary, home)
    print(f"{language}: persisted form and worker seed verified", flush=True)
    with window() as step:
        step(start() + hits(25) + shot("universe") + press("memory-motion")
             + press("memory-browser-toggle") + wait("memory-browser") + text("276") + shot("overview")
             + press("memory-category-preference") + wait("memory-entry-" + first)
             + text("Review language · 3") + shot("category"))
        step(press("memory-entry-" + first) + wait("memory-edit") + text("Local notes") + shot("detail")
             + press("memory-edit") + wait("memory-reason") + shot("edit")
             + 'await app.scroll("id:memory-editor-body",400)\n' + press("memory-advanced")
             + align("memory-editor-body", "memory-source-agent", 425)
             + shot("advanced") + press("memory-editor-close"))
        step(press("memory-archive") + press("memory-archive-save")
             + text("This field is required." if english else "请填写此项。") + shot("archive")
             + press("memory-archive-close") + press("memory-delete") + wait("memory-delete-confirm")
             + shot("delete") + press("memory-delete-cancel") + press("memory-detail-close")
             + press("memory-category-allTypes"))
        step(input_text("memory-query", "Release") + 'await app.submit("id:memory-query")\n'
             + hits(3) + until('!app.texts().includes("25")') + shot("query")
             + 'await app.clear("id:memory-query")\n' + hits(25)
             + menu("Orchard", capture=True) + hits(5) + shot("project")
             + menu("Atlas") + hits(5) + text("Project path unavailable" if english else "项目路径不可用")
             + shot("project-missing"))
        step(menu("Project path…" if english else "指定项目路径…") + wait("memory-project-path")
             + shot("choose-project") + input_text("memory-project-path", child)
             + 'await app.submit("id:memory-project-path")\n'
             + text("This path is not registered" if english else "此路径尚未登记")
             + text("Orchard · ") + shot("project-candidate")
             + menu("Global" if english else "全局") + hits(25) + shot("reduced-motion"))

        connect_preview(step)
        step(press("tab-maintenance") + wait("memory-show-projects") + text("Atlas") + shot("maintenance")
             + 'await app.scroll("id:memory-show-projects",600)\n' + press("memory-show-projects")
             + text("Orchard") + press("memory-details") + 'await app.scroll("id:memory-open-data",600)\n'
             + shot("maintenance-details"))
        calls_preview(step)
        step(press("tab-memories") + hits(25) + press("memory-motion"))
        # Swap only a disposable fixture directory while the view is idle. A new
        # directory identity forces the real metadata cache to read the damaged copy.
        records = home / "plugin-data/ai-memory/global/records"
        pristine = base / "pristine"
        damaged = base / "damaged"
        shutil.copytree(records, damaged)
        (damaged / f"{uuid4()}.json").write_text("{")
        records.rename(pristine)
        try:
            damaged.rename(records)
            step(press("memory-refresh") + hits(25)
                 + text("Some memories could not be loaded" if english else "部分记忆未能加载")
                 + shot("refresh-partial"))
            records.rename(damaged)
            records.touch(exist_ok=False)
            # controller.ts keeps previous.data on a failed refresh. loadFailed
            # only applies to an empty graph; unmapped codes use operation_failed.
            error = "The operation could not be completed" if english else "操作未能完成"
            step(press("memory-refresh") + hits(25) + text(error)
                 + until('!app.texts().some(s=>s.includes('
                         + json.dumps("Some memories could not be loaded" if english else "部分记忆未能加载")
                         + '))') + shot("refresh-error"))
        finally:
            if records.is_dir():
                records.rename(damaged)
            elif records.is_file():
                records.unlink()
            pristine.rename(records)
        step(press("memory-refresh") + hits(25)
             + until(f'!app.texts().some(s=>s.includes({json.dumps(error)}))'))
    assert (home / "mcp.json").read_bytes() == original_config
    with owner(binary, home) as call:
        assert len(rows(call)) == 25 and call("get", {"scope": "global", "id": first})["revision"] == 1
    if output:
        publish(states, output, width)
    print(f"{language} {width}x800 {theme}: memory, projects, previews, maintenance and recovery verified",
          flush=True)


def publish(states, output, width):
    # Normalize Retina captures to the original CSS viewport without retaining raw copies.
    hashes = set()
    for name, path in states:
        assert path.stat().st_size > 1024, name
        if struct.unpack(">II", path.read_bytes()[16:24]) != (width, 800):
            subprocess.run(["/usr/bin/sips", "--resampleWidth", str(width), path], check=True,
                           stdout=subprocess.DEVNULL)
        data = path.read_bytes()
        assert struct.unpack(">II", data[16:24]) == (width, 800), name
        digest = sha256(data).digest()
        assert digest not in hashes, f"Duplicate state {name}"
        hashes.add(digest)
        shutil.copyfile(path, output / path.name)
    print(f"{len(states)} distinct AppKit captures. Original-only states not synthesized: "
          "uncertain, webgl-lost, calls, call-detail.", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path)
    parser.add_argument("--language", choices=("en", "zh"))
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--preview-only", dest="focused", action="store_const", const="preview",
                       help="Recheck only local Connect previews and empty Call Records")
    modes.add_argument("--calls-only", dest="focused", action="store_const", const="calls",
                       help="Recheck only empty Call Records and refresh")
    modes.add_argument("--seed-only", action="store_true", help="Check the private worker fixture without NSH")
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS")
    binary = (Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "debug/flyenv-plugin-worker").resolve()
    if not binary.is_file():
        parser.error("Build the local worker with cargo build --locked -p flyenv-plugin-worker")
    output = args.screenshots_dir.resolve() if args.screenshots_dir else None
    if output and not args.seed_only:
        output.mkdir(parents=True, exist_ok=True)
    for appearance in APPEARANCES:
        if args.language and appearance[0] != args.language:
            continue
        with tempfile.TemporaryDirectory(prefix="flyenv-memory-") as tmp:
            base = Path(tmp).resolve()
            if args.seed_only:
                seed(binary, setup(base, appearance[1], appearance[2]), simulate_manual=True)
                print(f"{appearance[0]}: isolated worker seed and reopen verified")
            else:
                run(base, output, binary, appearance, args.focused)


if __name__ == "__main__":
    main()
