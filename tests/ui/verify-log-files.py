"""Exercise the production Nginx log tabs on AppKit, using only a new temporary data root."""
import json
import os
import subprocess
import tempfile
import threading
from pathlib import Path

STEPS = """
await app.press("id:tab-errorLog")
await app.waitUntil(() => app.texts().some(t => t.includes("fixture-log")), {timeout: 30000})
await app.waitFor("id:log-overview")
await app.screenshot(SCREENSHOT)
await app.press("id:log-reveal")
await app.press("id:log-refresh")
await app.waitUntil(() => app.texts().some(t => t.includes("fixture-log")))
app.onDialog(() => "Cancel")
await app.press("id:log-clear")
await app.waitUntil(() => app.texts().some(t => t.includes("fixture-log")))
app.onDialog(() => "Confirm")
await app.press("id:log-clear")
await app.waitFor("text:Log cleared")
await app.press("id:tab-accessLog")
await app.waitUntil(() => app.texts().some(t => t.includes("fixture-access")))
"""


def main():
    repo = Path(__file__).resolve().parents[2]
    capture = Path(tempfile.mkdtemp(prefix="flyenv-log-captures-")) / "error-log.png"
    with tempfile.TemporaryDirectory(prefix="flyenv-log-test-") as directory:
        root = Path(directory)
        logs = root / "nginx/common/logs"
        stop = threading.Event()

        def seed():
            # Give ownership of the new root to the application before writing its test logs.
            while not (root / "nginx/initialized").is_file():
                if stop.wait(0.1):
                    return
            (logs / "access.log").write_text("GET /fixture-access HTTP/1.1\n")
            (logs / "error.log").write_text(
                "2026/12/11 10:00:00 [warn] 123#0: fixture-log\n"
                + "2026/12/11 10:00:01 [error] fixture: 測試 " + " repeated" * 30 + "\n"
            )

        producer = threading.Thread(target=seed)
        producer.start()
        try:
            subprocess.run(
                ["nsh", "test", "App.tsx", "--target", "macos"],
                cwd=repo,
                env={**os.environ, "FLYENV_POC_HOME": directory},
                input=STEPS.replace("SCREENSHOT", json.dumps(str(capture))),
                text=True,
                check=True,
            )
            assert (logs / "error.log").stat().st_size == 0
            assert (logs / "access.log").read_text() == "GET /fixture-access HTTP/1.1\n"
            assert capture.is_file()
            print(f"Verified both files. Window capture: {capture}")
        finally:
            stop.set()
            producer.join()


if __name__ == "__main__":
    main()
