"""Compare the official FRP adapters with the isolated FlyEnv window on macOS arm64.

Requires Python 3.11+, the two pinned plugin archives and cached NSH build dependencies.
Only local NSH traffic is allowed. Executables are disposable sleep/exit fixtures.
No FRP connects, listens, opens a browser, or reads a real certificate.
"""
from urllib.parse import quote
import tomllib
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
REFERENCE = ROOT / "docs/v1/evidence/macos/original/frp-plugin/shots/receipts.jsonl"
PACKAGES = {
    "frpc": ("0.4.9", "ae0bc0cb3d8864bea935fcb594ccbe52c695e6d17a2f1d1ebbbcd8e335613de0"),
    "frps": ("0.3.1", "8c5a5f6f8d07632e6bdafb037250b4e42ee04ce857eb9d04f1e6bf2ad8205dd3"),
}
SETTLE = "await app.wait(380)\n"
DISMISS = 'if (app.shows("id:notice-close")) await app.press("id:notice-close")\n'


def profile(base, key, locale, theme):
    version, digest = PACKAGES[key]
    archive = ROOT.parent / "FlyEnv/dist/plugins-release" / f"{key}-{version}.flyenv-plugin"
    manifest = ROOT / f"crates/application/src/plugins/{key}.json"
    home = base / "data"
    home.mkdir(mode=0o700)
    records = json.loads((ROOT / "docs/v1/INVENTORY.json").read_text())["entries"]
    visible = {r["id"].split(".", 1)[1]: False for r in records if r["id"].startswith("module.")}
    visible[key] = True
    (home / "module-visibility.json").write_text(json.dumps({"showItem": visible, "onboardingVersion": 1}))
    (home / "settings.json").write_text(json.dumps({
        "locale": locale, "theme": theme, "accent": "#409eff",
        "editorConfig": {"theme": "vs-dark", "fontSize": 16, "lineHeight": 2},
    }))
    assert sha256(archive.read_bytes()).hexdigest() == digest
    raw = subprocess.check_output(["/usr/bin/tar", "-xOf", archive, f"{key}/plugin.json"],
                                  env={"LC_ALL": "C"})
    info = json.loads(raw)
    assert info == json.loads(manifest.read_text())
    assert (info["id"], info["version"], info["apiVersion"]) == (key, version, 1)
    assert info["module"]["typeFlag"] == key
    folder = home / "plugins" / key / version
    for owner in ("render", "fork"):
        assert info["entry"][owner] == f"{owner}/index.mjs"
        (folder / owner).mkdir(parents=True)
        (folder / owner / "index.mjs").touch(mode=0o600)
    (folder / "plugin.json").write_bytes(raw)
    secret = secrets.token_hex(32)
    private = home / ".plugin-install-secret"
    private.write_text(secret)
    private.chmod(0o600)
    token = sha256(f"{secret}:{key}:{version}:".encode() + raw).hexdigest()
    state = home / "plugins.json"
    state.write_text(json.dumps({"version": 2, "sources": [], "plugins": {key: {
        "activeVersion": version, "installToken": token, "source": "official", "enabled": True,
    }}}))
    state.chmod(0o600)
    env = application_environment(base, base / "fnm", base / "nvm")
    allowed = {"USER", "LOGNAME", "SHELL", "TMPDIR", "PATH", "CARGO_HOME", "RUSTUP_HOME", "NSH_HOME",
               "NSH_CACHE", "FNM_DIR", "NVM_DIR", "FLYENV_DATA_ROOT", "SDKROOT", "DEVELOPER_DIR",
               "RUSTUP_TOOLCHAIN", "CARGO_TARGET_DIR", "CARGO_PROFILE_DEV_DEBUG", "CARGO_INCREMENTAL",
               "CARGO_BUILD_JOBS"}
    env = {name: value for name, value in env.items() if name in allowed}
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base), ZDOTDIR=str(base),
               FLYENV_PLUGIN_REGISTRY_URL="http://127.0.0.1:1/unused",
               NO_PROXY="127.0.0.1,localhost", no_proxy="127.0.0.1,localhost", TZ="Asia/Shanghai")

    env.update(LANG="en_US.UTF-8", LC_ALL="en_US.UTF-8")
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
    return f'await app.waitFor("id:{key}",{{timeout:12000}})\n'


def press(key):
    return wait(key) + f'await app.press("id:{key}")\n'


def absent(key):
    return f'await app.waitUntil(()=>!app.shows("id:{key}"))\n'


def displayed(text):
    return f'await app.waitUntil(()=>app.texts().join("").includes({json.dumps(text)}),{{timeout:10000}})\n'


def enabled(key, value=True):
    return (wait(key) + f'await app.waitUntil(()=>app.enabled("id:{key}")==={json.dumps(value)},'
            '{timeout:12000})\n')


def paste(key, value):
    return wait(key) + f'await app.paste("id:{key}",{{text:{json.dumps(value)}}})\n'


def value(key, content):
    return wait(key) + f'expect(app.value("id:{key}")).toBe({json.dumps(content)})\n'


def seed(home, key, source):
    target = home / key
    cache = target / "cache"
    cache.mkdir(parents=True)
    (target / "initialized").touch()
    (cache / "frp-darwin-arm64.json").write_text(json.dumps(["0.65.0", "0.64.0"]))
    binary = home / "app" / key / "0.65.0" / key
    binary.parent.mkdir(parents=True)
    binary.write_text(f"""#!/bin/sh
set -eu
test "$1" = "-c"
test "$2" = "$HOME/{key}.toml"
test -f "$2"
test "$PWD/{key}" = "$0"
if test -f "$HOME/exit-on-restart"; then
    echo 'fixture restart refused' >&2
    exit 7
fi
echo '[2026-12-16 09:00:00] [I] {key} started'
exec /bin/sleep 180
""")
    binary.chmod(0o700)
    config = target / (key + ".toml")
    if key == "frpc":
        assert [p["name"] for p in tomllib.loads(source)["proxies"]] == ["ssh", "docs", "legacy"]
        empty = source.split("[[proxies]]", 1)[0]
        config.write_text(empty)
        (target / "office.toml").write_text("# Office\n" + empty)
        (target / "configs.json").write_text(json.dumps({"active": config.name, "notes": {"office.toml": "Office"}}))
    else:
        # Skip the server's bind preflight. Omit all dashboard endpoints before
        # interacting with the button. Restore the reference text for Conf only.
        config.write_text('bindAddr = "127.0.0.1"\nbindPort = 0\n')
    assert not tomllib.loads(config.read_text()).get("webServer")
    return binary, config


def confirm_delete(step, name, zh, accept):
    # Native AlertDialog is answered at the OS boundary and is absent from
    # app.screenshot. Assert its payload and verify the actual mutation separately.
    answer = ("确定" if zh else "Confirm") if accept else ("取消" if zh else "Cancel")
    step(f'app.onDialog(()=>"{answer}")\n' + press("frpc-delete-" + name)
         + f'await app.waitUntil(()=>JSON.stringify(app.dialogs()).includes("{name}"))\n' + SETTLE)


def proxies(step, shot, config, source, zh):
    config.write_text(source)
    step(press("tab-proxies") + enabled("frpc-edit-ssh") + enabled("frpc-edit-docs")
         + enabled("frpc-edit-legacy", False) + enabled("frpc-delete-legacy") + shot("proxies-list"))
    step(press("frpc-edit-docs") + value("frpc-crtPath", "/fixture/docs.crt")
         + value("frpc-keyPath", "/fixture/docs.key") + value("frpc-domains", "docs.example.test\napi.example.test")
         + enabled("frpc-choose-crtPath") + enabled("frpc-choose-keyPath")
         + shot("proxy-edit-https") + press("frpc-close") + absent("frpc-submit"))
    step(press("frpc-addProxy") + value("frpc-localIP", "127.0.0.1") + value("frpc-localPort", "8080")
         + value("frpc-remotePort", "6080") + shot("proxy-add") + press("frpc-submit")
         + wait("frpc-error") + displayed("代理名称不能为空" if zh else "Enter a proxy name.")
         + shot("proxy-required") + press("frpc-error-close") + absent("frpc-error") + paste("frpc-proxy-name", "  demo  "))
    assert config.read_text() == source
    for kind in ("udp", "http", "https", "tcpmux"):
        step(press("frpc-type") + wait("frpc-type-tcpmux") + (shot("proxy-types") if kind == "udp" else "")
             + press("frpc-type-" + kind) + absent("frpc-type-tcpmux")
             + (wait("frpc-remotePort") if kind == "udp" else absent("frpc-remotePort") + wait("frpc-domains"))
             + (paste("frpc-domains", " demo.example.test\n\n api.example.test ") if kind == "http" else "")
             + (wait("frpc-crtPath") if kind == "https" else absent("frpc-crtPath")) + shot("proxy-" + kind))
    marker = config.parent / "exit-on-restart"
    marker.touch()
    step(press("frpc-submit") + wait("frpc-edit-demo") + absent("frpc-submit")
         + displayed("配置已保存。服务未能应用变更" if zh else "Changes saved. Could not apply the changes.")
         + shot("proxy-restart-failed") + DISMISS)
    marker.unlink()
    assert "fixture restart refused" in (config.parent / "frpc-start-error.log").read_text()
    saved = config.read_text()
    rows = tomllib.loads(saved)["proxies"]
    assert rows[:-1] == tomllib.loads(source)["proxies"]
    assert rows[-1] == dict(name="demo", type="tcpmux", localIP="127.0.0.1", localPort=8080,
                            customDomains=["demo.example.test", "api.example.test"], multiplexer="httpconnect")
    confirm_delete(step, "demo", zh, False)
    assert config.read_text() == saved
    confirm_delete(step, "demo", zh, True)
    step(absent("frpc-edit-demo") + enabled("frpc-edit-docs") + DISMISS)
    assert tomllib.loads(config.read_text()) == tomllib.loads(source)


def profiles(step, shot, config, zh):
    state = config.parent / "configs.json"
    staging = config.parent / "staging.toml"
    step(enabled("frpc-activate-frpc.toml", False) + enabled("frpc-activate-office.toml")
         + value("frpc-note-office.toml", "Office") + shot("profiles-list")
         + paste("frpc-note-frpc.toml", "  Local  ") + shot("profile-note")
         + 'await app.keyboard.press("enter")\n' + SETTLE + enabled("frpc-newProfile"))
    assert json.loads(state.read_text())["notes"]["frpc.toml"] == "Local"
    step(press("frpc-newProfile") + wait("frpc-profile-name") + shot("profile-add")
         + paste("frpc-profile-name", "  staging  ") + paste("frpc-profile-note", "  QA  ")
         + shot("profile-filled") + press("frpc-submit") + enabled("frpc-delete-staging.toml") + DISMISS)
    assert staging.is_file() and json.loads(state.read_text())["notes"][staging.name] == "QA"
    confirm_delete(step, staging.name, zh, False)
    assert staging.is_file()
    confirm_delete(step, staging.name, zh, True)
    step(absent("frpc-delete-staging.toml") + DISMISS)
    assert not staging.exists() and staging.name not in json.loads(state.read_text())["notes"]
    for name in ("office.toml", "frpc.toml"):
        key = "frpc-activate-" + name
        step(enabled(key) + press(key) + wait("notice-close") + enabled(key, False) + DISMISS)
        assert json.loads(state.read_text())["active"] == name
    step(press("frpc-edit-office.toml") + wait("frpc-config-editor") + displayed("# Office")
         + shot("config-office") + press("tab-service"))


def documents(step, shot, config, zh):
    key = config.stem
    source = config.read_text()
    editor = key + "-config-editor"
    config.write_bytes(b"\xff")
    step(press("tab-config") + wait("notice-close") + shot("config-error") + DISMISS + press("tab-service"))
    assert config.read_bytes() == b"\xff"
    config.write_text(source)
    step(press("tab-config") + wait(editor) + displayed("serverPort = 7000" if key == "frpc" else "bindPort = 7000")
         + 'expect(app.texts().join("").includes("# Office")).toBe(false)\n' + shot("config-source"))
    saved = source.rstrip() + "\n# UI fixture\n"
    step(paste(editor, " ") + 'await app.keyboard.press("mod+a")\n' + paste(editor, saved)
         + enabled("config-save") + press("config-save") + wait("notice-close") + DISMISS)
    assert config.read_text().strip() == saved.strip()
    if key == "frpc":
        assert (config.parent / "office.toml").read_text().startswith("# Office\n")
    log = config.with_suffix(".log")
    # Multiple fixture starts append lines. Use the single matching reference line.
    first = log.read_text().splitlines()[0]
    assert first == f"[2026-12-16 09:00:00] [I] {key} started"
    log.write_text(first + "\n")
    step(press("tab-logs") + wait(key + "-log") + displayed(key + " started") + enabled("log-refresh")
         + shot("log-service") + press("tab-service"))
    log.unlink()
    step(press("tab-logs") + displayed("当前无日志" if zh else "No Logs") + enabled("log-clear", False)
         + shot("log-empty"))


def exercise(step, shot, ref, binary, config):
    key = ref["flag"]
    zh = ref["lang"] == "zh"
    suffix = quote(str(binary), safe="")
    start, stop = "service-start-" + suffix, "service-stop-" + suffix
    step(f'await app.setViewport({ref["width"]},800)\n' + press("nav-" + key) + wait(key + "-tabs")
         + press("tab-service") + enabled(start) + absent("frps-dashboard") + shot("service-stopped")
         + press(start) + shot("service-busy") + enabled(stop) + DISMISS
         + (enabled("frps-dashboard") if key == "frps" else absent("frps-dashboard")) + shot("service-running"))
    if key == "frps":
        # A valid, endpoint-free table with extra parsing work keeps the pending
        # button observable even on a fast machine. Avoid opening any URL.
        config.write_text("".join(f"f{i}=0\n" for i in range(500_000)))
        assert config.stat().st_size < 8 * 1024 * 1024
        step(press("frps-dashboard") + 'expect(app.enabled("id:frps-dashboard")).toBe(false)\n' + shot("dashboard-opening", 0)
             + displayed("配置中未启用" if zh else "dashboard is disabled") + shot("dashboard-disabled") + DISMISS)
    step(enabled(stop) + press(stop) + enabled(start) + absent("frps-dashboard") + DISMISS)
    step(press("tab-versions") + wait("tab-static") + absent("tab-brew") + absent("tab-port")
         + displayed("0.65.0") + displayed("0.64.0") + shot("version-static") + press("tab-service"))
    if key == "frpc":
        # Real operation serialization holds the file lock during the two-second
        # service startup. Trigger a concurrent read to capture both loading states.
        step(enabled(start) + press(start) + 'await app.wait(200)\n' + press("tab-proxies")
             + wait("frpc-loading") + enabled("frpc-addProxy", False) + shot("proxies-loading")
             + enabled("frpc-addProxy") + absent("frpc-loading") + DISMISS
             + displayed("暂无代理" if zh else "No proxies yet.") + shot("proxies-empty")
             + press("tab-service") + enabled(stop))
        proxies(step, shot, config, ref["source"], zh)
        step(press("tab-service") + enabled(start) + press(start) + 'await app.wait(200)\n'
             + press("tab-profiles") + wait("frpc-loading") + shot("profiles-loading")
             + absent("frpc-loading") + enabled("frpc-activate-office.toml") + DISMISS
             + press("tab-service") + enabled(stop) + press(stop) + enabled(start) + DISMISS
             + press("tab-profiles") + absent("frpc-loading"))
        profiles(step, shot, config, zh)
    else:
        step(absent("tab-proxies") + absent("tab-profiles"))
        config.write_text(ref["source"])
    documents(step, shot, config, zh)


def run(base, output, ref, seed_only):
    key, lang, theme, width = (ref[k] for k in ("flag", "lang", "theme", "width"))
    home, env = profile(base, key, "zh-CN" if lang == "zh" else "en", theme)
    binary, config = seed(home, key, ref["source"])
    if seed_only:
        print(lang, key, "isolated fixtures verified")
        return
    states = {}

    def shot(name, delay=380):
        assert name in ref["states"] and name not in states
        path = base / f"{lang}-{width}-{theme}-{key}-{name}.png"
        states[name] = path
        return (f'await app.wait({delay})\n' if delay else "") + (
            f'await app.screenshot({json.dumps(str(path))})\n' if output else "")

    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        exercise(step, shot, ref, binary, config)
    expected = set(ref["states"]) - {"proxy-delete", "profile-delete"}
    assert set(states) == expected, set(states) ^ expected
    if output:
        output.mkdir(parents=True, exist_ok=True)
        digests = set()
        for path in states.values():
            if struct.unpack(">II", path.read_bytes()[16:24]) != (width, 800):
                subprocess.run(["/usr/bin/sips", "--resampleWidth", str(width), path], check=True,
                               stdout=subprocess.DEVNULL)
            png = path.read_bytes()
            assert struct.unpack(">II", png[16:24]) == (width, 800)
            digest = sha256(png).digest()
            assert digest not in digests, path.name
            digests.add(digest)
            shutil.copyfile(path, output / path.name)
    print(lang, key, len(states), "window states verified", flush=True)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--language", choices=("en", "zh"))
    cli.add_argument("--module", choices=PACKAGES)
    cli.add_argument("--screenshots-dir", type=Path)
    cli.add_argument("--seed-only", action="store_true")
    args = cli.parse_args()
    if sys.platform != "darwin" or os.uname().machine != "arm64" or not __debug__:
        cli.error("The arm64 macOS test requires Python assertions")
    os.umask(0o077)
    for line in REFERENCE.read_text().splitlines():
        ref = json.loads(line)
        if (args.language and args.language != ref["lang"]) or (args.module and args.module != ref["flag"]):
            continue
        with tempfile.TemporaryDirectory(prefix="flyenv-frp-") as tmp:
            run(Path(tmp).resolve(), args.screenshots_dir, ref, args.seed_only)
