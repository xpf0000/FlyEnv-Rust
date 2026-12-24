"""Exercise the Node .npmrc tab in the normal macOS App using disposable HOME profiles."""
import argparse
import json
from pathlib import Path
import tempfile
import time

from native_window import live_window
from node_window import application_environment, show_node_navigation

# Same synthetic file as tests/parity/original-renderer/node-npmrc-adapters.mjs.
SOURCE = """# Private fixture
registry=https://registry.npmjs.org/
disturl=https://registry.npmjs.org/-/binary/node/
sass_binary_site=https://registry.yarnpkg.com/node-sass
# phantomjs_cdnurl=https://r.cnpmjs.org/phantomjs
chromedriver_cdnurl=https://r.cnpmjs.org/-/binary/chromedriver/
electron_mirror=https://registry.npmjs.org/-/binary/electron/
audit=false
"""
LINKED = """# Private fixture
registry=https://registry.npmmirror.com/
disturl=https://registry.npmmirror.com/-/binary/node/
sass_binary_site=https://registry.npmmirror.com/node-sass
# phantomjs_cdnurl=https://r.cnpmjs.org/phantomjs
chromedriver_cdnurl=https://registry.npmmirror.com/-/binary/chromedriver/
electron_mirror=https://registry.npmmirror.com/-/binary/electron/
audit=false
"""
FIELDS = ("registry", "disturl", "sass_binary_site", "phantomjs_cdnurl", "chromedriver_cdnurl",
          "operadriver_cdnurl", "electron_mirror", "electron_builder_binaries_mirror")
ENABLED = {"registry", "disturl", "sass_binary_site", "chromedriver_cdnurl", "electron_mirror"}
EDITOR = "node-npmrc-editor"


def wait(name):
    return f'await app.waitFor("id:{name}",{{timeout:20000}})\n'


def press(name):
    return wait(name) + f'await app.press("id:{name}")\n'


def displayed(text):
    return f'await app.waitUntil(()=>app.texts().join("").includes({json.dumps(text)}),{{timeout:12000}})\n'


def replace(text):
    return (f'await app.paste("id:{EDITOR}",{{text:" "}})\nawait app.keyboard.press("mod+a")\n'
            + f'await app.paste("id:{EDITOR}",{{text:{json.dumps(text)}}})\n')


def cards(enabled):
    return wait("common-registry") + "".join(
        f'expect(app.count("id:common-{name}")).toBe(1)\n'
        f'expect(app.enabled("role:combobox[{name}]")).toBe({json.dumps(name in enabled)})\n'
        f'expect(app.accessibility("role:checkbox[{name}]")?.checked).toBe("{str(name in enabled).lower()}")\n'
        for name in FIELDS)


def tools(zh, available):
    reveal = "在文件夹中显示配置文件" if zh else "Show configuration in folder"
    return ("".join(f'expect(app.count("id:config-{key}")).toBe(0)\n'
                    for key in ("default", "documentation", "check"))
            + 'expect(app.count("id:config-reload")).toBe(1)\n'
            + "".join(f'expect(app.count({json.dumps(selector)})).toBe(1)\n'
                      f'expect(app.enabled({json.dumps(selector)})).toBe({json.dumps(available)})\n'
                      for selector in ("label:" + reveal, "id:config-save", "id:config-import", "id:config-export", "id:config-search")))


def saved(file, expected):
    for _ in range(100):
        if file.is_file() and not file.is_symlink() and file.read_text() == expected:
            return
        time.sleep(0.05)
    raise AssertionError("The private configuration did not reach the expected revision")


def run(base, screenshots, lang):
    if (base == Path.home().resolve() or base.parent != Path(tempfile.gettempdir()).resolve()
            or not base.name.startswith("flyenv-profile-") or any(base.iterdir())):
        raise ValueError("An empty disposable HOME is required")
    zh = lang == "zh"
    root = base / "Library/Application Support/FlyEnv-Native-PoC"
    root.mkdir(parents=True)
    show_node_navigation(root)
    settings = dict(locale="zh-CN" if zh else "en", theme="dark" if zh else "light", accent="#409eff",
                    editorConfig=dict(theme="vs-dark", fontSize=16, lineHeight=2))
    (root / "settings.json").write_text(json.dumps(settings))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base))
    mode = root / "node-common-config.json"
    config = base / ".npmrc"
    with config.open("x") as fixture:
        fixture.write(SOURCE)

    def launch():
        return live_window("App.tsx", root, env=env, private_profile=True, startup_timeout=900)

    def shot(suffix=""):
        if not screenshots:
            return ""
        name = screenshots / f"{lang}-node-npmrc{suffix}.png"
        return f'await app.wait(300)\nawait app.screenshot({json.dumps(str(name))})\n'

    enter = (f'await app.setViewport({900 if zh else 1200},800)\n' + press("nav-node") + wait("node-tabs")
             + press("tab-npmrc") + wait("tab-common") + displayed(".npmrc"))
    code = press("tab-code") + wait(EDITOR)
    common = press("tab-common") + wait("common-registry")
    with launch() as steps:
        steps(enter + wait(EDITOR) + displayed("# Private fixture") + tools(zh, True) + shot())
        stamp = config.stat()
        steps(press("config-save") + common + cards(ENABLED) + shot("-common"))
        assert config.stat().st_mtime_ns == stamp.st_mtime_ns and config.stat().st_ino == stamp.st_ino
        steps(press("common-registry")
              + "".join(f'await app.waitFor("role:option[{label}]")\n'
                        for label in ("npm", "yarn", "tencent", "cnpm", "taobao", "npmMirror", "huawei"))
              + shot("-select") + 'await app.press("role:option[taobao]")\n'
              + 'await app.waitUntil(()=>app.texts().filter(s=>s==="taobao").length===5)\n'
              + shot("-linked") + code + displayed("registry=https://registry.npmmirror.com/")
              + displayed("# phantomjs_cdnurl=https://r.cnpmjs.org/phantomjs") + shot("-draft"))
        assert config.read_text() == SOURCE
        steps(press("config-save") + displayed("操作成功" if zh else "Success") + shot("-saved"))
        saved(config, LINKED)

        # Match the original 500 ms race. No wait, screenshot or second request before Save.
        steps(common + 'await app.press("role:checkbox[electron_mirror]")\nawait app.press("id:config-save")\n')
        saved(config, LINKED.replace("electron_mirror=https://registry.npmmirror.com/-/binary/electron/\n", ""))
        # The current session remembers the last disabled value, even across a mode switch.
        steps(code + common + 'await app.press("role:checkbox[electron_mirror]")\n' + code
              + displayed("electron_mirror=https://registry.npmmirror.com/-/binary/electron/"))
        edited = LINKED + "fund=false\n"
        steps(replace(edited) + 'await app.keyboard.press("mod+s")\n')
        saved(config, edited)
        steps(common + cards(ENABLED))
        saved(mode, "true")

    with launch() as steps:
        # Check the remembered mode before pressing either mode control.
        steps(enter + cards(ENABLED) + 'expect(app.count("id:node-npmrc-editor")).toBe(0)\n'
              + code + displayed("fund=false"))
        assert config.read_text() == edited
        saved(mode, "false")
        external = "audit=true\n"
        config.write_text(external)
        steps(replace("fund=true\n") + press("config-save") + wait("notice-error") + displayed("fund=true"))
        assert config.read_text() == external
        cancel, accept = ("取消", "确定") if zh else ("Cancel", "Confirm")
        steps(f'app.onDialog(()=>"{cancel}")\n' + press("config-reload") + displayed("fund=true"))
        steps(f'app.onDialog(()=>"{accept}")\n' + press("config-reload") + displayed("audit=true")
              + 'await app.waitUntil(()=>app.enabled("id:config-reload"))\n')
        assert config.read_text() == external
    config.unlink()
    with launch() as steps:
        missing = "未找到配置文件, 请重新选择版本" if zh else "No config file found, please reselect the version"
        steps(enter + wait(EDITOR) + displayed(missing) + tools(zh, False) + shot("-missing")
              + press("tab-common") + 'await app.waitUntil(()=>!app.count("id:node-npmrc-editor"))\n'
              + 'expect(app.count("id:common-registry")).toBe(0)\n' + tools(zh, False)
              + 'expect(app.layout("id:config-save").y).toBeGreaterThan(725)\n' + shot("-missing-common"))
        saved(mode, "true")
    assert not config.exists() and not config.is_symlink()

    # Existing empty file is distinct from missing (original 1ef3d3ee).
    config.touch(exist_ok=False)
    with launch() as steps:
        steps(enter + cards(set()) + tools(zh, True) + shot("-empty-common"))
        assert config.read_bytes() == b""
        steps('await app.press("role:checkbox[disturl]")\n' + code
              + displayed("disturl=https://registry.npmjs.org/-/binary/node/") + common
              + press("common-disturl") + 'await app.press("role:option[huawei]")\nawait app.press("id:config-save")\n')
        target = "disturl=https://repo.huaweicloud.com/repository/npm/-/binary/node/"
        steps(code + displayed(target) + 'await app.waitUntil(()=>app.enabled("id:config-save"))\n')
        assert config.read_text().splitlines() == [target]
    print(lang, "private .npmrc, mirror propagation, immediate save, Cmd+S, mode, missing and empty passed", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path)
    parser.add_argument("--lang", choices=["en", "zh"])
    args = parser.parse_args()
    output = args.screenshots_dir.resolve() if args.screenshots_dir else None
    if output:
        output.mkdir(parents=True, exist_ok=True)
    for language in ([args.lang] if args.lang else ["en", "zh"]):
        with tempfile.TemporaryDirectory(prefix="flyenv-profile-") as tmp:
            run(Path(tmp).resolve(), output, language)
