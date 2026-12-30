"""Limit a disposable test window's virtualized sidebar to the requested search engine."""
import json
from pathlib import Path
import subprocess

from native_window import root


def show_search_navigation(home, module):
    inventory = json.loads((root / "docs/v1/INVENTORY.json").read_text())
    show = {entry["id"].split(".", 1)[1]: False for entry in inventory["entries"]
            if entry["id"].startswith("module.")}
    show[module] = True
    (home / "module-visibility.json").write_text(json.dumps({"showItem": show, "onboardingVersion": 1}))


def empty_switch_hint(module, zh):
    # The accessible name includes the service. The visible tooltip is only
    # the localized reason from Aside/ServiceSwitch.vue and core/ASide.ts.
    reason = json.dumps("未找到可用版本。请前往版本管理下载安装，或检查已安装的版本。" if zh else
                        "No usable version found. Open the Version tab to download a version or check your installed versions.")
    return (f'await app.waitUntil(()=>app.accessibility("id:switch-{module}")?.label?.includes({reason}))\n'
            f'await app.hover("id:switch-{module}")\nawait app.wait(120)\n'
            f'expect(app.texts().includes({reason})).toBe(false)\n'
            f'await app.waitUntil(()=>app.texts().includes({reason}),{{timeout:2000}})\n'
            f'await app.waitUntil(()=>app.layout("text:"+{reason})?.width===320)\n'
            f'expect(app.layout("text:"+{reason}).height).toBe({40 if zh else 60})\n'
            f'expect(app.layout("text:"+{reason}).x).toBe(277)\n'
            'await app.hover("id:tab-service")\n'
            f'await app.waitUntil(()=>!app.texts().includes({reason}))\n')


def file_tooltips(module, zh, log=False, *, common=True):
    """Conf/index.vue and Log/tool.vue use their own hints in both locales."""
    actions = []
    if log:
        actions.append(("log-reveal", "Open", "打开"))
    else:
        if common and module in ("meilisearch", "opensearch"):
            actions.extend([("tab-code", "Raw File", "配置文件"), ("tab-common", "Common Settings", "常用设置")])
        actions.extend([("config-reveal", "Open File", "在文件夹中显示文件"),
                        ("config-save", "Save File Ctrl + s", "保存文件 Ctrl + s")])
        if module not in ("elasticsearch", "opensearch"):
            actions.append(("config-default", "Load Default File", "加载默认配置"))
        actions.extend([("config-import", "Load Custom File", "加载自定义配置"),
                        ("config-export", "Save As Custom File", "另存为")])
    return "".join(
        f'await app.hover("id:{key}")\nawait app.waitUntil(()=>app.texts().includes({json.dumps(chinese if zh else english)}))\n'
        for key, english, chinese in actions
    ) + 'await app.hover("id:tab-service")\n'


def verify_system_copy(step, action, expected):
    # The test driver's input clipboard is distinct from NSPasteboard.general.
    helper = Path(__file__).with_name("search-clipboard.swift")
    with subprocess.Popen(["/usr/bin/swift", helper, expected], stdout=subprocess.PIPE,
                          stdin=subprocess.PIPE, text=True) as driver:
        assert driver.stdout.readline().strip() == "ready", "Could not preserve the pasteboard"
        try:
            step(action)
        finally:
            driver.communicate("\n", timeout=30)
        assert driver.returncode == 0, f"AppKit copy or restoration failed ({driver.returncode})"
