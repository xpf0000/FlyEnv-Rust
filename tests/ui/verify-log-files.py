"""Exercise the production Nginx log tabs on AppKit, using only a new temporary data root."""
import argparse
import json
import os
import subprocess
import tempfile
import threading
from pathlib import Path

STEPS = """
await app.setViewport(1200, 800)
if (app.layout("id:sidebar")?.width === 45) await app.press("id:sidebar-fold")
await app.waitUntil(() => app.layout("id:sidebar")?.width === 280)
await app.press("id:tab-accessLog")
await app.waitFor("text:No Logs")
await app.waitFor("id:nginx-access-log")
await app.waitFor("id:log-overview")
expect(app.texts().some(text => text.includes("Operation failed"))).toBe(false)
const buttons = ["id:log-reveal", "id:log-refresh", "id:log-clear"]
const enabled = value => buttons.every(id => app.enabled(id) === value)
await app.waitUntil(() => enabled(false))
const panel = app.layout("id:log-panel")
const paneFile = PANEL_FILE + "-" + [panel.x, panel.y, panel.width, panel.height].map(Math.round).join("-") + ".png"
await app.screenshot(paneFile)
await app.waitUntil(() => enabled(true) && !app.texts().includes("No Logs"))
await app.waitFor("id:nginx-access-log")
await app.waitFor("id:log-overview")
await app.screenshot(EMPTY_IMAGE)
await app.press("id:log-refresh")
app.onDialog(() => "Confirm")
await app.press("id:log-clear")
await app.waitFor("text:Success")
expect(app.count("id:notice-close")).toBe(1)
expect(app.layout("id:notice-close").y < 58).toBe(true)
await app.press("id:notice-close")
await app.press("id:tab-errorLog")
await app.waitUntil(() => app.texts().some(t => t.includes("fixture-log")), {timeout: 30000})
await app.waitFor("id:log-overview")
await app.screenshot(CONTENT_IMAGE)
await app.press("id:log-reveal")
await app.press("id:log-refresh")
await app.waitUntil(() => app.texts().some(t => t.includes("fixture-log")))
app.onDialog(() => "Cancel")
await app.press("id:log-clear")
expect(app.count("id:notice-close")).toBe(0)
expect(app.count("id:message-error")).toBe(0)
await app.waitUntil(() => app.texts().some(t => t.includes("fixture-log")))
app.onDialog(() => "Confirm")
await app.press("id:log-clear")
await app.waitFor("text:Success")
expect(app.count("id:notice-close")).toBe(1)
expect(app.layout("id:notice-close").y < 58).toBe(true)
await app.press("id:notice-close")
await app.press("id:tab-accessLog")
await app.waitUntil(() => app.texts().some(t => t.includes("fixture-access")))
"""


def main():
    repo = Path(__file__).resolve().parents[2]
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path)
    options = parser.parse_args()
    capture = (options.screenshots_dir or Path(tempfile.mkdtemp(prefix="flyenv-log-captures-"))).resolve()
    capture.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-log-test-") as directory:
        (Path(directory) / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
        root = Path(directory)
        (root / "settings.json").write_text(json.dumps({
            "locale": "en", "theme": "light", "accent": "#409eff",
            "editorConfig": {"theme": "auto", "fontSize": 16, "lineHeight": 2},
        }))
        logs = root / "nginx/common/logs"
        stop = threading.Event()

        def seed():
            # Give ownership of the new root to the application before writing its test logs.
            while not (root / "nginx/initialized").is_file():
                if stop.wait(0.1):
                    return
            (logs / "error.log").write_text(
                "2026/12/11 10:00:00 [warn] 123#0: fixture-log\n"
                + "2026/12/11 10:00:01 [error] fixture: 測試 " + " repeated" * 30 + "\n"
            )

            while not any(milestones.glob("pane-*.png")):
                if stop.wait(0.1):
                    return
            (logs / "access.log").touch()
            while not (milestones / "content.png").exists():
                if stop.wait(0.1):
                    return
            (logs / "access.log").write_text("GET /fixture-access HTTP/1.1\n")

        milestones = root / "captures"
        milestones.mkdir()
        steps = STEPS.replace("PANEL_FILE", json.dumps(str(milestones / "pane")))
        for name in ["empty", "content"]:
            steps = steps.replace(name.upper() + "_IMAGE", json.dumps(str(milestones / (name + ".png"))))
        producer = threading.Thread(target=seed)
        producer.start()
        try:
            subprocess.run(
                ["nsh", "test", "App.tsx", "--target", "macos"],
                cwd=repo,
                env={**os.environ, "FLYENV_POC_HOME": directory},
                input=steps,
                text=True,
                check=True,
            )
            assert (logs / "error.log").stat().st_size == 0
            assert (logs / "access.log").read_text() == "GET /fixture-access HTTP/1.1\n"
            missing_image = next(milestones.glob("pane-*.png"))
            x, y, width, height = map(int, missing_image.stem.split("-")[1:])
            print(f"AppKit Log panel at ({x}, {y}), {width} × {height} points.")
            for name in ["missing", "empty", "content"]:
                image = missing_image if name == "missing" else milestones / f"{name}.png"
                screenshot = image.read_bytes()
                (capture / f"log-{name}.png").write_bytes(screenshot)
                # PNG IHDR width in physical pixels divided by the window width in points.
                scale = int.from_bytes(screenshot[16:20], "big") / 1200
                subprocess.run(
                    ["sips", "--cropToHeightWidth", str(round(height * scale)), str(round(width * scale)),
                     "--cropOffset", str(round(y * scale)), str(round(x * scale)),
                     str(image), "--out", str(capture / f"log-{name}-pane.png")],
                    check=True, stdout=subprocess.DEVNULL,
                )
            print(f"Verified missing, zero-byte and populated logs, clear and file isolation. Window captures: {capture}")
        finally:
            stop.set()
            producer.join()


if __name__ == "__main__":
    main()
