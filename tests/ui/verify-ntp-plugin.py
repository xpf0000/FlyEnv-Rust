"""Exercise the official NTP Server plugin with a private macOS profile.

No package code or service runs. Only loopback connections are allowed
for the local NSH development host. The version page is expected to be offline.
"""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import secrets
import shlex
import shutil
import struct
import subprocess
import sys
import tempfile

from native_window import live_window
from node_window import application_environment

ROOT = Path(__file__).resolve().parents[2]
KEY = "ntp-server"
VERSION = "0.1.7"
ARCHIVE = ROOT.parent / "FlyEnv/dist/plugins-release" / f"{KEY}-{VERSION}.flyenv-plugin"
REFERENCE = ROOT / "docs/v1/evidence/macos/original/ntp-plugin/shots/receipts.jsonl"
DIGEST = "7fd5232d9e2b6fe7cc7f951012fe9ab7bc60ba264151a96ae6c04777bfb84e1b"
MANIFEST = ROOT / "crates/application/src/plugins/ntp-server.json"
DEFAULT = ROOT / "crates/modules/ntp-server/src/config.json"
EDITOR = "ntp-config-editor"
LOG = "2026-12-16 09:00:00 Listening on 0.0.0.0:12300\n2026-12-16 09:00:12 Client 127.0.0.1\n"
ERROR_LOG = "2026-12-16 08:55:31 listen udp :12300: bind: address already in use\n"
SETTLE = "await app.wait(380)\n"


def check_single_flight():
    # A live window cannot reliably force two IPC completions into a chosen
    # order. Exercise the real controller separately with a deferred client.
    source = r"""
const assert = require("node:assert/strict")
const fs = require("node:fs")
const ts = require("../FlyEnv/node_modules/typescript")
const timers = new Set()
const imports = {
  "nsh": { signal: value => Object.assign(() => value, { set(next) { value = next } }) },
  "../../../components/UI": {},
  "../../../core/Notification": { fail: assert.fail },
  "../../../lang": { t: key => key },
  "./lang": { t: key => key },
}
function load(file) {
  const source = fs.readFileSync("src/" + file + ".ts", "utf8")
  const compiled = ts.transpileModule(source, {
    compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
  })
  const bindings = {}
  const timeout = (f, duration) => { assert.equal(duration, 30000); timers.add(f); return f }
  const read = id => { assert.ok(imports[id], id); return imports[id] }
  Function("exports", "require", "setTimeout", "clearTimeout", compiled.outputText)(
    bindings, read, timeout, f => timers.delete(f))
  return bindings
}
imports["../../../core/Module/DocumentController"] = load("core/Module/DocumentController")
imports["../config"] = load("plugins/NtpServer/config")
const { createSettings } = load("plugins/NtpServer/render/settings")
async function verify() {
  const pending = []
  const readConfig = target => new Promise((resolve, reject) => pending.push({ target, resolve, reject }))
  const controller = createSettings({ readConfig }, assert.fail)
  const first = controller.prepareConfig()
  const usage = controller.load()
  assert.equal(controller.prepareConfig(), first)
  assert.equal(controller.load(), usage)
  assert.deepEqual(pending.map(p => p.target), [undefined, "getSettings"])
  assert.equal(timers.size, 2)
  pending[1].reject(Error("missing"))
  assert.equal(await usage, undefined)
  assert.equal(timers.size, 1)
  Array.from(timers)[0]()
  assert.equal(await first, undefined)
  assert.equal(controller.error(), "requestTimeout")
  const retry = controller.prepareConfig()
  pending[2].resolve({ path: "fixture", revision: "2", text: "{}" })
  assert.equal(await retry, "fixture")
  pending[0].resolve({ path: "late", revision: "1", text: "[]" })
  const read = controller.load()
  pending[3].resolve({ path: "fixture", text: '{"ntp":{"listenAddress":"[::]:12301"}}' })
  assert.equal((await read).settings.port, 12301)
  assert.equal(controller.document.file().revision, "2")
  assert.equal(controller.error(), "")
  assert.equal(timers.size, 0)
}
verify().then(() => console.log("NTP controller coalescing, timeout and retry verified"),
              error => { console.error(error); process.exitCode = 1 })
"""
    subprocess.run(["node", "--input-type=commonjs", "-"], input=source, text=True, cwd=ROOT, check=True)


def profile(base, locale, theme, *, online=False):
    home = base / "data"
    home.mkdir(mode=0o700)
    records = json.loads((ROOT / "docs/v1/INVENTORY.json").read_text())["entries"]
    visible = {r["id"].split(".", 1)[1]: False for r in records if r["id"].startswith("module.")}
    visible[KEY] = True
    (home / "module-visibility.json").write_text(json.dumps({"showItem": visible, "onboardingVersion": 1}))
    (home / "settings.json").write_text(json.dumps({
        "locale": locale, "theme": theme, "accent": "#409eff",
        "editorConfig": {"theme": "vs-dark", "fontSize": 16, "lineHeight": 2},
    }))
    assert sha256(ARCHIVE.read_bytes()).hexdigest() == DIGEST
    raw = subprocess.check_output(["/usr/bin/tar", "-xOf", ARCHIVE, f"{KEY}/plugin.json"],
                                  env={"LC_ALL": "C"})
    info = json.loads(raw)
    assert info == json.loads(MANIFEST.read_text())
    assert (info["id"], info["version"], info["apiVersion"]) == (KEY, VERSION, 1)
    assert info["module"]["typeFlag"] == KEY
    folder = home / "plugins" / KEY / VERSION
    for owner in ("render", "fork"):
        assert info["entry"][owner] == f"{owner}/index.mjs"
        (folder / owner).mkdir(parents=True)
        (folder / owner / "index.mjs").touch(mode=0o600)
    (folder / "plugin.json").write_bytes(raw)
    secret = secrets.token_hex(32)
    private = home / ".plugin-install-secret"
    private.write_text(secret)
    private.chmod(0o600)
    token = sha256(f"{secret}:{KEY}:{VERSION}:".encode() + raw).hexdigest()
    state = home / "plugins.json"
    state.write_text(json.dumps({"version": 2, "sources": [], "plugins": {KEY: {
        "activeVersion": VERSION, "installToken": token, "source": "official", "enabled": True,
    }}}))
    state.chmod(0o600)
    env = application_environment(base, base / "fnm", base / "nvm")
    for key in list(env):
        if key.startswith(("FLYENV_PLUGIN_", "FLYENV_MCP_", "FLYENV_AI_", "XDG_")) or key.lower() in (
                "http_proxy", "https_proxy", "all_proxy", "codex_home", "claude_config_dir"):
            del env[key]
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base), ZDOTDIR=str(base),
               FLYENV_PLUGIN_REGISTRY_URL="http://127.0.0.1:1/unused",
               NO_PROXY="127.0.0.1,localhost", no_proxy="127.0.0.1,localhost", TZ="Asia/Shanghai")
    if online:
        # Only the separate prebuilt-service check opts in to external downloads.
        for name in ("HTTP_PROXY", "HTTPS_PROXY"):
            if name in os.environ:
                env[name] = os.environ[name]
        return home, env
    # With no installed versions the actual VersionManager enters Static on
    # mount. Deny non-loopback IP traffic throughout the native child tree.
    wrapper = base / "bin/nsh"
    wrapper.parent.mkdir()
    executable = shutil.which("nsh")
    assert executable
    policy = ('(version 1)(allow default)(deny network-outbound (remote ip "*:*"))'
              '(allow network-outbound (remote ip "localhost:*"))')
    wrapper.write_text('#!/bin/sh\nexec /usr/bin/sandbox-exec -p ' + shlex.quote(policy)
                       + ' ' + shlex.quote(executable) + ' "$@"\n')
    wrapper.chmod(0o700)
    env.update(PATH=str(wrapper.parent) + os.pathsep + env["PATH"],
               CARGO_NET_OFFLINE="true", HTTP_PROXY="http://127.0.0.1:1", HTTPS_PROXY="http://127.0.0.1:1")
    assert shutil.which("nsh", path=env["PATH"]) == str(wrapper)
    return home, env


def wait(key):
    return f'await app.waitFor("id:{key}",{{timeout:15000}})\n'


def press(key):
    return wait(key) + f'await app.press("id:{key}")\n'


def absent(key):
    return f'await app.waitUntil(()=>!app.shows("id:{key}"))\n'


def displayed(text):
    return f'await app.waitUntil(()=>app.texts().join("").includes({json.dumps(text)}),{{timeout:10000}})\n'


def replace(text):
    return (f'await app.paste("id:{EDITOR}",{{text:" "}})\nawait app.keyboard.press("mod+a")\n'
            + f'await app.paste("id:{EDITOR}",{{text:{json.dumps(text)}}})\n')


def field(key, value):
    return (wait(key) + f'await app.clear("id:{key}")\nawait app.type("id:{key}",{json.dumps(value)})\n'
            + f'expect(app.value("id:{key}")).toBe({json.dumps(value)})\n')


def choose(title):
    selector = json.dumps("role:option[" + title + "]")
    return f"await app.waitFor({selector})\nawait app.press({selector})\n"


def run(base, output, reference, seed_only):
    language, width, theme = (reference[key] for key in ("lang", "width", "theme"))
    zh = language == "zh"
    home, env = profile(base, "zh-CN" if zh else "en", theme)
    directory = home / KEY
    config = directory / "config.json"
    defaults = json.loads(DEFAULT.read_text())
    assert defaults == {**reference["offset"], "clock": {"mode": "real"}}
    if seed_only:
        print(language, "manifest, private profile and default JSON verified")
        return

    states = {}

    def shot(state):
        if output is None:
            return SETTLE
        target = base / f"{language}-{width}-{theme}-ntp-plugin-{state}.png"
        states[state] = target
        pointer = 'await app.hover("id:tab-config")\n' if state.startswith("config-") and state != "config-modes" else ""
        return pointer + SETTLE + f"await app.screenshot({json.dumps(str(target))})\n"

    def window():
        return live_window("App.tsx", home, env=env, startup_timeout=1200)

    start = (f"await app.setViewport({width},800)\n" + press("nav-ntp-server") + wait("ntp-tabs")
             + wait("tab-static") + absent("tab-brew") + absent("tab-port") + absent("ntp-usage"))
    code = press("tab-code") + wait(EDITOR)
    common = press("tab-common") + wait("ntp-clockMode")
    save = press("config-save") + wait("notice-close") + press("notice-close")
    checks = ''.join(f'expect(app.enabled("id:config-{key}")).toBe(true)\n'
                     for key in ("save", "import", "export", "reveal"))
    with window() as step:
        step(start + press("tab-service")
             + displayed("未发现已安装的 NTP Server 版本。" if zh else "No installed NTP Server version found.")
             + absent("ntp-usage") + shot("service-empty"))
        assert directory.is_dir() and not config.exists()
        # Hold a directory at the configuration path to exercise the real
        # initialization error and retry without writing a synthetic config.
        config.mkdir()
        step(press("tab-config") + wait("ntp-config-error") + wait("ntp-config-retry")
             + shot("config-unavailable"))
        config.rmdir()
        step(press("ntp-config-retry") + wait(EDITOR) + displayed("0.0.0.0:12300")
             + checks + absent("config-default") + shot("config-source"))
        assert config.read_bytes() == DEFAULT.read_bytes() and (config.stat().st_mode & 0o777) == 0o600
        created = config.stat()
        step(press("config-save") + SETTLE + absent("notice-close") + common
             + wait("ntp-upstreamServers") + shot("config-real")
             + press("ntp-clockMode") + shot("config-modes") + choose("实时" if zh else "Real time"))
        assert config.stat().st_mtime_ns == created.st_mtime_ns
        step(press("ntp-upstreamSync") + choose("禁用" if zh else "Disabled")
             + absent("ntp-upstreamServers") + shot("config-upstream-off")
             + press("ntp-upstreamSync") + choose("启用" if zh else "Enabled")
             + wait("ntp-upstreamServers") + field("ntp-listenPort", "0") + wait("ntp-config-error")
             + shot("config-invalid-port") + code + displayed("0.0.0.0:12300"))
        step(common + absent("ntp-config-error") + press("ntp-clockMode") + choose("时间偏移" if zh else "Offset")
             + absent("ntp-upstreamSync") + wait("ntp-offsetSeconds")
             + press("ntp-aheadWeek") + press("ntp-aheadYear") + press("ntp-behindHours")
             + shot("config-offset") + code + displayed("-7200") + shot("config-offset-source"))
        assert config.read_bytes() == DEFAULT.read_bytes()
        # Rapid tab re-entry must preserve the valid draft without reloading
        # the saved real-time configuration or creating a second file.
        step(press("tab-logs") + press("tab-config") + wait(EDITOR) + displayed("-7200") + save)
        assert json.loads(config.read_text()) == reference["offset"]
        assert (config.stat().st_mode & 0o777) == 0o600
        step(replace(json.dumps(reference["frozen"], indent=2) + "\n") + common + wait("ntp-frozenTime")
             + displayed("2030-02-01 12:00:00") + shot("config-frozen")
             + press("ntp-resetRealTime") + wait("ntp-upstreamSync") + code)
        step(replace("{") + press("tab-common") + wait("ntp-config-error") + absent("ntp-clockMode")
             + shot("config-invalid-json") + code)
        assert json.loads(config.read_text()) == reference["offset"]
        advanced = {**defaults, "ntp": {**defaults["ntp"], "workers": 4}, "api": {"enabled": True}}
        step(replace(json.dumps(advanced, indent=2) + "\n") + common + field("ntp-listenHost", "::1")
             + field("ntp-listenPort", "12301") + field("ntp-upstreamServers", "a.test，b.test,c.test")
             + absent("ntp-config-error") + save)
        advanced["ntp"]["listenAddress"] = "[::1]:12301"
        advanced["upstream"]["servers"] = ["a.test", "b.test", "c.test"]
        assert json.loads(config.read_text()) == advanced
        print(language, "default creation, source, quick edits and save verified", flush=True)
        step(press("tab-logs") + wait("ntp-log-ntp.log") + displayed("当前无日志" if zh else "No Logs")
             + 'expect(app.enabled("id:log-clear")).toBe(false)\n' + shot("log-empty"))
        service_log = directory / "ntp.log"
        startup_log = directory / "ntp-start-error.log"
        service_log.write_text(LOG)
        startup_log.write_text(ERROR_LOG)
        step(displayed("Client 127.0.0.1") + 'expect(app.enabled("id:log-refresh")).toBe(true)\n'
             + shot("log-service") + press("tab-ntp-start-error.log") + wait("ntp-log-ntp-start-error.log")
             + displayed("address already in use") + shot("log-start-error"))
        with service_log.open("a") as stream:
            stream.write("Additional request in fixture\n")
        step(press("tab-ntp.log") + displayed("Additional request in fixture") + press("log-refresh")
             + displayed("Additional request in fixture"))
        assert service_log.read_text() == LOG + "Additional request in fixture\n"
        assert startup_log.read_text() == ERROR_LOG

    with window() as step:
        step(start + press("tab-config") + wait("ntp-listenHost")
             + 'expect(app.value("id:ntp-listenHost")).toBe("::1")\n'
             + 'expect(app.value("id:ntp-listenPort")).toBe("12301")\n'
             + 'expect(app.value("id:ntp-upstreamServers")).toBe("a.test, b.test, c.test")\n'
             + code + displayed("[::1]:12301") + press("tab-logs") + displayed("Additional request in fixture"))
        assert json.loads(config.read_text()) == advanced
    print(language, "log creation, selection, follow-up read and reopen verified", flush=True)
    if output is not None:
        assert len(states) == 14, list(states)
        output.mkdir(parents=True, exist_ok=True)
        checksums = set()
        for target in states.values():
            if struct.unpack(">II", target.read_bytes()[16:24]) != (width, 800):
                subprocess.run(["/usr/bin/sips", "--resampleWidth", str(width), target], check=True,
                               stdout=subprocess.DEVNULL)
            png = target.read_bytes()
            assert struct.unpack(">II", png[16:24]) == (width, 800)
            digest = sha256(png).digest()
            assert digest not in checksums, target.name
            checksums.add(digest)
            shutil.copyfile(target, output / target.name)
        print(language, len(states), "distinct AppKit captures", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--language", choices=("en", "zh"))
    parser.add_argument("--screenshots-dir", type=Path)
    parser.add_argument("--seed-only", action="store_true")
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS")
    check_single_flight()
    for line in REFERENCE.read_text().splitlines():
        reference = json.loads(line)
        if not args.language or reference["lang"] == args.language:
            with tempfile.TemporaryDirectory(prefix="flyenv-ntp-") as tmp:
                run(Path(tmp).resolve(), args.screenshots_dir, reference, args.seed_only)


if __name__ == "__main__":
    main()
