"""Exercise the production Nginx version tab against an isolated real package tree on macOS."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[2]
VERSIONS = ("1.28.0", "1.27.4")


def run_ui(home, steps):
    body = """import { test, open } from "nsh/test"
test("managed Nginx release workflow", async () => {
  const app = await open("./App.tsx", {platform: "macos", width: 1280, height: 820})
  await app.press("id:tab-versions")
""" + steps + "\n}, 360000)\n"
    with tempfile.NamedTemporaryFile("w", suffix=".test.tsx", prefix="VerifyStatic", dir=ROOT) as entry:
        entry.write(body)
        entry.flush()
        subprocess.run(["nsh", "test", entry.name, "--target", "macos"], cwd=ROOT, check=True,
                       env={**os.environ, "FLYENV_POC_HOME": str(home)})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    screenshots = args.screenshots_dir.resolve()
    screenshots.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-static-") as tmp:
        root = Path(tmp)
        (root / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
        steps = ""
        for index, version in enumerate(VERSIONS):
            steps += f'await app.waitFor("label:Install Nginx-{version}", {{timeout:60000}})\n'
            if index == 0:
                steps += f"""await app.press("label:Copy Nginx-{version}")
await app.waitUntil(() => (app.clipboard() ?? "").includes("nginx-{version}-macos-arm64.tar.xz"))
await app.press("id:package-{version}")
await app.waitFor("label:Cancel Nginx-{version}", {{timeout:20000}})
await app.press("label:Cancel Nginx-{version}")
await app.waitFor("label:Retry Nginx-{version}", {{timeout:20000}})
"""
            steps += f"""await app.press("id:package-{version}")
await app.waitFor("label:Uninstall Nginx-{version}", {{timeout: 120000}})
"""
        steps += f"""await app.screenshot({json.dumps(str(screenshots / "static-wide.png"))})
await app.setViewport(1024, 630)
await app.screenshot({json.dumps(str(screenshots / "static-reference-size.png"))})
await app.setViewport(860, 640)
await app.screenshot({json.dumps(str(screenshots / "static-narrow.png"))})"""
        run_ui(root, steps)
        packages = root / "nginx" / "packages"
        for version in VERSIONS:
            directory = packages / f"nginx-{version}"
            receipt = json.loads((directory / ".flyenv-install.json").read_text())
            # The current receipt identifies the catalog asset by version and URL.
            # Legacy receipts additionally carried the archive digest.
            assert receipt["version"] == version
            asset = urlsplit(receipt["url"])
            assert asset.scheme == "https" and asset.hostname == "github.com"
            assert asset.path.startswith("/jingjingxyk/build-static-nginx/releases/download/")
            assert asset.path.endswith(f"/nginx-{version}-macos-arm64.tar.xz")
            if "sha256" in receipt:
                assert len(receipt["sha256"]) == 64 and len(bytes.fromhex(receipt["sha256"])) == 32
            probe = subprocess.run([directory / "sbin/nginx", "-v"], capture_output=True, check=True)
            assert f"nginx/{version}" in (probe.stdout + probe.stderr).decode()
        version = VERSIONS[0]
        run_ui(root, f"""await app.waitFor("label:Uninstall Nginx-{version}", {{timeout:60000}})
app.onDialog(() => "Cancel")
await app.press("id:package-{version}")
await app.waitFor("label:Uninstall Nginx-{version}")
app.onDialog(() => "Confirm")
await app.press("id:package-{version}")
await app.waitFor("label:Install Nginx-{version}", {{timeout:60000}})""")
        assert not (packages / f"nginx-{version}").exists()
        assert (packages / f"nginx-{VERSIONS[1]}" / "sbin/nginx").is_file()
        print("Verified both published executables and receipts, relaunch, and isolated uninstall.")


if __name__ == "__main__":
    main()
