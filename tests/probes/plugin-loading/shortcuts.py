"""Build the migrated Command Shortcuts sources, using only the probe worker bridge."""
import base64
import json
import re
import os
from pathlib import Path
import shutil
import subprocess
import time

REPO = Path(__file__).resolve().parents[3]
ID = "command-shortcuts"
STORE = "flyenv-plugin-command-shortcuts-v1.json"


def build(root, version, run, pack):
    folder = root / f"{ID}-{version}"
    source = REPO / "plugins" / ID
    info = json.loads((source / "plugin.json").read_text())
    assert info["id"] == ID and info["apiVersion"] == 1
    plugin = folder / "plugins" / ID
    shutil.copytree(source, plugin)
    for name in ("src/lang", "src/components/UI", "assets/icons"):
        shutil.copytree(REPO / name, folder / name)
    for name in ("src/core/Notification.ts", "src/plugins/reactiveBind.ts"):
        (folder / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(REPO / name, folder / name)
    shutil.copy(REPO / "assets/flyenv.png", folder / "assets")
    shutil.copy(REPO / "src/theme/tokens.json", folder)
    (folder / "nsh.json").write_text(json.dumps(dict(name="Shortcuts", id="com.flyenv.shortcuts",
                                                    theme="tokens.json")))
    # No native extension or system picker is linked in the standalone app.
    render = plugin / "render"
    shutil.copy(render / "standalone.ts", render / "host.ts")
    transport = render / "transport.ts"
    transport.write_text(transport.read_text().replace("__BUILD__", str(version)))
    entry = Path(info["entry"]["render"]).with_suffix("")
    (folder / "entry.ts").write_text(f'import("./plugins/{ID}/{entry}").then(m=>console.log(m.default))')
    run("nsh", "build", "entry.ts", "--release", "--split", cwd=folder)
    package = folder / "dist"
    (package / "render").mkdir(parents=True)
    (package / "fork").mkdir()
    manifest = dict(id=ID, version=f"{version}.0.0", api=1, platform="darwin-arm64",
                    render="render/index.js", fork=f"fork/{ID}.plugin")
    (package / "plugin.json").write_text(json.dumps(manifest))
    # A split chunk cannot add files to the signed app's assets directory.
    out = folder / ".nsh/out"
    def inline(match):
        asset = out / "assets" / match.group(1)
        mime = {".svg": "svg+xml", ".png": "png"}[asset.suffix]
        return "data:image/" + mime + ";base64," + base64.b64encode(asset.read_bytes()).decode()
    js = re.sub(r"asset:/(assets/[A-Za-z0-9_./-]+)", inline, (out / "Module.js").read_text())
    assert "asset:/" not in js
    (package / manifest["render"]).write_text(js)
    worker = root / "src/bin/shortcuts"
    shutil.copytree((plugin / info["entry"]["fork"]).parent, worker, dirs_exist_ok=True)
    env = dict(os.environ, CARGO_TARGET_DIR=str(root / "target"), RUSTUP_TOOLCHAIN="stable",
               SHORTCUTS_BUILD=str(version))
    env["PATH"] = str(Path.home() / ".cargo/bin") + ":" + env["PATH"]
    run("cargo", "build", "--quiet", "--offline", "--bin", "shortcuts", cwd=root, env=env)
    shutil.copy(root / "target/debug/shortcuts", package / manifest["fork"])
    return pack(folder, version, ID)


class Catalog:
    def __init__(self, root, ax, press):
        self.root, self.ax, self.press = root, ax, press
        self.path = root / "FlyEnv's test folder"
        self.path.mkdir()
        self.file = root / "profile" / STORE
        self.description = "Print directory"
        self.text = "pwd\nprintf 'FlyEnv probe'"

    def shot(self, pid, name):
        if directory := os.environ.get("FLYENV_PROBE_SHOTS"):
            time.sleep(.45)
            window = subprocess.check_output([self.root / "form", str(pid), "window", "-"], text=True)
            subprocess.run(["/usr/sbin/screencapture", "-x", "-o", "-l", window.strip(),
                            Path(directory) / (name + ".png")], check=True)

    def create(self, pid):
        def fill(field, text):
            self.ax("wait", "shortcuts-" + ("folder" if field in ("name", "path") else "command") + "-dialog")
            subprocess.run([self.root / "form", str(pid), field, text], check=True, timeout=10)

        self.ax("enabled", "shortcuts-empty-add")
        self.shot(pid, "empty")
        self.ax("press", "shortcuts-empty-add")
        fill("name", "My Workspace")
        fill("path", str(self.path))
        self.press("shortcuts-dialog-save", "My Workspace")
        self.ax("absent", "shortcuts-folder-dialog")
        folder = json.loads(self.file.read_text())["folders"][0]
        self.ax("press", "shortcuts-add-command-" + folder["id"])
        fill("description", "Print directory")
        fill("command", self.text)
        self.press("shortcuts-dialog-save", "Print directory")
        self.ax("absent", "shortcuts-command-dialog")
        self.saved = self.file.read_bytes()
        self.verify()

    def edit(self, pid):
        self.verify()
        self.shot(pid, "catalog")
        command = json.loads(self.saved)["folders"][0]["commands"][0]
        self.ax("press", "shortcuts-edit-command-" + command["id"])
        self.ax("wait", "shortcuts-command-dialog")
        self.shot(pid, "edit")
        self.description = "Updated directory"
        subprocess.run([self.root / "form", str(pid), "description", self.description], check=True, timeout=10)
        self.press("shortcuts-dialog-save", self.description)
        self.ax("absent", "shortcuts-command-dialog")
        self.saved = self.file.read_bytes()
        assert json.loads(self.saved)["folders"][0]["commands"][0]["id"] == command["id"]
        self.verify()

    def persisted(self):
        assert self.saved == self.file.read_bytes()
        folder, = json.loads(self.saved)["folders"]
        command, = folder["commands"]
        assert (folder["name"], folder["path"]) == ("My Workspace", str(self.path))
        assert (command["description"], command["command"]) == (self.description, self.text)

    def verify(self):
        self.ax("wait-label", "My Workspace")
        self.ax("wait-label", self.description)
        self.persisted()
        print("Shortcuts folder and multiline command verified")
