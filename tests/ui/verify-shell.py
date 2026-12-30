"""Capture the production shell on macOS with a real Nginx selection in an isolated profile."""
import argparse
import json
from pathlib import Path
import os
import shutil
import subprocess
import tempfile

root = Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
args = parser.parse_args()
screens = args.screenshots_dir.resolve()
screens.mkdir(parents=True, exist_ok=True)
binary = shutil.which("nginx")
if not binary:
    raise SystemExit("Put a local nginx executable on PATH for the selected-version run.")
subprocess.run([binary, "-v"], check=True)
with tempfile.TemporaryDirectory(prefix="flyenv-shell-") as home:
    (Path(home) / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    profile = Path(home) / "nginx-preferences.json"
    profile.write_text(json.dumps({"dirs": [], "notes": {}, "selected": binary}))
    suite = """
import { test, open, expect } from "nsh/test"
test("loaded Nginx selection preserves the active tab across navigation, locale and theme changes", async () => {
  const app = await open("./App.tsx", { platform: "macos", width: 1200, height: 800 })
  await app.waitUntil(() => app.accessibility("id:tab-service")?.selected === true)
  await app.press("id:tab-errorLog")
  await app.waitFor("text:No Logs")
  await app.press("id:nav-settings")
  await app.press("id:nav-nginx")
  await app.waitFor("text:No Logs")
  expect(app.accessibility("id:tab-errorLog")?.selected).toBe(true)
  expect(app.layout("id:sidebar")?.width).toBe(280)
  await app.screenshot(WIDE)
  await app.press("id:nav-settings")
  await app.press("id:settings-theme")
  await app.press("text:Dark Theme")
  await app.press("id:settings-language")
  await app.wait(300)
  await app.keyboard.press("end")
  await app.waitFor("text:zh - 中文-简体")
  await app.press("text:zh - 中文-简体")
  await app.setViewport(959, 640)
  await app.waitUntil(() => app.layout("id:sidebar")?.width === 45)
  await app.press("id:nav-nginx")
  await app.waitFor("text:当前无日志")
  expect(app.accessibility("id:tab-errorLog")?.selected).toBe(true)
  await app.screenshot(NARROW)
})
""".replace("WIDE", json.dumps(str(screens / "shell-wide.png"))).replace(
        "NARROW", json.dumps(str(screens / "shell-narrow.png")))
    with tempfile.NamedTemporaryFile("w", dir=root, suffix=".test.tsx", prefix="VerifyShell") as entry:
        entry.write(suite)
        entry.flush()
        subprocess.run(["nsh", "test", entry.name, "--target", "macos"], cwd=root, check=True,
                       env={**os.environ, "FLYENV_POC_HOME": home})
