"""Check a signed macOS app's tray language before and after an appearance commit."""
import argparse
import json
from pathlib import Path
import plistlib
import subprocess
import tempfile

from packaged_window import await_result, launch_packaged


def verify(app, base):
    info = plistlib.loads((app / "Contents/Info.plist").read_bytes())
    program = app / "Contents/MacOS" / info["CFBundleExecutable"]
    helper = base / "tray-controls"
    subprocess.run(["/usr/bin/swiftc", Path(__file__).with_name("packaged-application.swift"), "-o", helper],
                   check=True)
    home = base / "data"
    for directory in [home, base / "user", base / "legacy"]:
        directory.mkdir()
    (home / "module-visibility.json").write_text(json.dumps({"onboardingVersion": 1, "showItem": {"nginx": False}}))
    settings = home / "settings.json"
    initial = {"locale": "en", "theme": "light", "accent": "#409eff", "trayStyle": "modern"}
    original_bytes = json.dumps(initial).encode()
    settings.write_bytes(original_bytes)
    with launch_packaged(program, base, home) as child:
        def drive(action, control):
            subprocess.run([helper, str(child.pid), info["CFBundleIdentifier"], action, control],
                           check=True, timeout=20)

        def choose_chinese():
            drive("press-combo", "Language")
            drive("press-choice", "简体中文")

        def check_modern_tray(label):
            drive("hide-private-main", "main")
            drive("open-modern-tray", "FlyEnv")
            drive("wait-label", label)
            drive("press", "tray-show")
            drive("verify-modern-tray-restore", "main")

        drive("press", "nav-settings")
        drive("press", "tab-base")
        drive("wait-label", "Language")
        backup = base / "saved.json"
        settings.rename(backup)
        settings.mkdir()
        choose_chinese()
        drive("wait", "notice-close")
        drive("wait-label", "Language")
        drive("press", "notice-close")
        assert not list(settings.iterdir())
        check_modern_tray("Show Main Window")
        settings.rmdir()
        backup.rename(settings)
        assert settings.read_bytes() == original_bytes

        choose_chinese()
        drive("wait-label", "语言")
        chinese = {**initial, "locale": "zh-CN"}
        await_result(lambda: json.loads(settings.read_bytes()) == chinese, "Language was not committed")
        check_modern_tray("显示主界面")
        drive("press-combo", "托盘弹窗样式")
        drive("press-choice", "经典")
        await_result(lambda: json.loads(settings.read_bytes()) == {**chinese, "trayStyle": "classic"},
                     "Classic tray style was not committed")
        drive("hide-private-main", "main")
        drive("choose-classic-tray-command", "显示主界面")
        drive("press", "sidebar-exit")
        drive("press-title", "确定")
        assert child.wait(timeout=10) == 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--app", type=Path, required=True)
    app = parser.parse_args().app.resolve(strict=True)
    subprocess.run(["/usr/bin/codesign", "--verify", "--deep", "--strict", app], check=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-release-tray-language-", dir="/tmp") as directory:
        verify(app, Path(directory).resolve())
    print("Verified language in Settings, Modern and Classic tray, and exit confirmation.")
