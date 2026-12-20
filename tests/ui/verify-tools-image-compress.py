"""Drive the production image compression page in an isolated macOS window."""
import argparse
import json
import os
import struct
import subprocess
import tempfile
import time
import zlib
from pathlib import Path
from native_window import live_window
from node_window import application_environment, show_node_navigation

ROOT = Path(__file__).resolve().parents[2]
EVIDENCE = ROOT / "docs/v1/evidence/macos/tools-image-compress"
PREFIX = "id:image-compress-"


def png(path):
    def chunk(tag, value):
        return struct.pack(">I", len(value)) + tag + value + struct.pack(">I", zlib.crc32(tag + value))
    width, height = 64, 32
    row = b"\0" + bytes([20, 90, 200]) * width
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
                     + chunk(b"IDAT", zlib.compress(row * height)) + chunk(b"IEND", b""))


def click(name):
    return f'await app.waitFor("{PREFIX}{name}")\nawait app.press("{PREFIX}{name}")\n'


HOST = "nsh-app-flyenv-native-macos-host"


def host_pid():
    output = subprocess.check_output(["/bin/ps", "-axo", "pid=,ppid=,command="], text=True)
    rows = [line.split(None, 2) for line in output.splitlines() if len(line.split(None, 2)) == 3]
    runners = {pid for pid, parent, command in rows if parent == str(os.getpid())
               and Path(command.split()[0]).name == "nsh" and command.split()[1:3] == ["run", "App.tsx"]}
    [pid] = [pid for pid, parent, command in rows if parent in runners and f"/{HOST} --dev-server " in command]
    return pid


def choose(step, helper, control, action, path):
    with subprocess.Popen([helper, host_pid(), HOST, action, path]) as panel:
        step(click(control))
        assert panel.wait(timeout=25) == 0, f"{action} ended with {panel.returncode}"


def await_file(path):
    deadline = time.monotonic() + 20
    while time.monotonic() < deadline:
        if path.is_file():
            contents = path.read_bytes()
            if len(contents) >= 24:
                return contents
        time.sleep(0.1)
    raise AssertionError(f"No completed export at {path}")


def png_dimensions(contents):
    assert contents.startswith(b"\x89PNG\r\n\x1a\n")
    return struct.unpack(">II", contents[16:24])


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--smoke-only", action="store_true", help="verify navigation and drag-and-drop without system panels")
parser.add_argument("--restart-only", action="store_true")
parser.add_argument("--narrow-only", action="store_true")
parser.add_argument("--same-directory", action="store_true")
parser.add_argument("--controls-only", action="store_true")
parser.add_argument("--compare", nargs=2, type=Path, metavar=("BASIC_PNG", "JPEG_PNG"))
args = parser.parse_args()

with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-image-test-") as temp:
    root = Path(temp).resolve()
    home = root / "data"
    home.mkdir()
    show_node_navigation(home)
    flags = home / "module-visibility.json"
    visibility = json.loads(flags.read_text())
    inventory = json.loads((ROOT / "docs/v1/INVENTORY.json").read_text())
    for entry in inventory["entries"]:
        if entry["id"].startswith("module."):
            visibility["showItem"][entry["id"].split(".", 1)[1]] = False
    visibility["showItem"].update(node=False, tools=True)
    flags.write_text(json.dumps(visibility))
    (home / "settings.json").write_text('{"locale":"zh-CN","theme":"light","accent":"#409eff"}')
    source = root / "FlyEnv-Input.png"
    broken = root / "broken.png"
    broken.write_bytes(b"broken image")
    png(source)
    output = EVIDENCE if os.environ.get("FLYENV_IMAGE_RECORD") == "1" else root
    if args.compare or args.controls_only:
        output = Path(tempfile.mkdtemp(prefix="flyenv-private-comparison-"))
        print(output, flush=True)
    helper = root / "drive-panel"
    if not args.smoke_only:
        subprocess.run(["/usr/bin/swiftc", ROOT / "tests/ui/packaged-application.swift", "-o", helper],
                       check=True, timeout=90)
    private_user = root / "user"
    private_user.mkdir()
    env = application_environment(root, root / "fnm", root / "nvm")
    env.update(HOME=str(private_user), CFFIXED_USER_HOME=str(private_user), ZDOTDIR=str(private_user),
               LANG="en_US.UTF-8")
    destination, backup, exported = (root / ("FlyEnv-Positive-" + label)
                                     for label in ("Output", "Backup", "Export"))
    for directory in (destination, backup, exported):
        directory.mkdir()
    if args.same_directory:
        source = source.rename(destination / source.name)
        broken = broken.rename(destination / broken.name)
        second = destination / "Second.png"
        png(second)
    original = source.read_bytes()
    def shot(name):
        return 'await app.wait(350)\n' + f'await app.screenshot({json.dumps(str(output / (name + ".png")))})\n'

    if not args.narrow_only:
        with live_window("App.tsx", home, env=env, startup_timeout=900, background=args.smoke_only) as step:
            step('await app.setViewport(1200, 800)\n'
                 'await app.wait(400)\nawait app.scroll("id:sidebar", 5000)\n'
                 'await app.waitFor("id:nav-tools")\nawait app.press("id:nav-tools")\n'
                 'await app.waitFor("id:tools-open-ImageCompress")\nawait app.press("id:tools-open-ImageCompress")\n'
                 'await app.waitFor("id:image-compress-batch")\n'
                 'await app.wait(300)\n'
                 f'await app.screenshot({json.dumps(str(output / "rust-batch-1200-zh-light.png"))})\n'
                 f'await app.dropFiles("{PREFIX}files", {json.dumps([source.as_uri(), broken.as_uri()])})\n'
                 'await app.waitUntil(() => app.texts().includes("64x32"), {timeout: 16000})\n'
                 'await app.waitUntil(() => app.texts().some(t => t.includes("Unsupported")), {timeout: 16000})\n'
                 f'await app.screenshot({json.dumps(str(output / "rust-batch-files-1200-zh-light.png"))})\n'
                 + click("tab-basic")
                 + f'await app.waitFor("{PREFIX}field-width")\n')

            print("IMG-UI-01: Tools navigation, valid and invalid file drop, and Basic tab passed", flush=True)
            step('await app.press("id:sidebar-fold")\nawait app.press("id:tools-fold")\nawait app.setViewport(1448, 1055)\n'
                 + shot("basic-empty"))
            if args.same_directory:
                step(f'await app.type("{PREFIX}field-width", "32")\n' + click("tab-batch")
                     + f'await app.dropFiles("{PREFIX}files", {json.dumps([second.as_uri()])})\n'
                     + 'await app.waitUntil(() => app.texts().filter(t => t==="64x32").length===2)\n')
                choose(step, helper, "destination", "choose-private-folder", destination)
                step(click("run") + 'await app.waitUntil(()=>app.texts().filter(t=>t==="32x16").length===2,{timeout:16000})\n'
                     + shot("same-directory"))
                for path in (source, second):
                    assert path.read_bytes() == original
                    assert png_dimensions(await_file(destination / (path.stem + "-compressed.png"))) == (32, 16)
                assert not (destination / "broken-compressed.png").exists()
                print("IMG-UI-07: two same-directory copies, both originals intact, bad item isolated", flush=True)
                raise SystemExit(0)
            if args.compare or args.controls_only:
                step(click("tab-texture") + click("field-texture.enabled") + shot("texture-enabled")
                     + click("field-texture.color") + shot("texture-color")
                     + 'await app.waitFor("id:picker-area")\nawait app.drag("id:picker-area",{x:85,y:-60})\n'
                     + shot("texture-picked") + 'await app.press("id:picker-ok")\n' + shot("texture-ok")
                     + click("field-texture.color")
                     + 'await app.drag("id:picker-area",{x:-55,y:25})\nawait app.keyboard.press("escape")\n'
                     + shot("texture-cancel") + click("field-texture.enabled") + click("tab-watermark") + click("field-watermark.enabled")
                     + shot("watermark-enabled") + click("field-watermark.content.color") + shot("watermark-color")
                     + 'await app.press("id:picker-clear")\n' + click("clear-watermark.content.text")
                     + shot("watermark-cleared") + 'await app.press("text:图片水印")\n'
                     + f'await app.type("{PREFIX}field-watermark.imageOptions.imagePath", "/tmp/overlay.png")\n'
                     + click("clear-watermark.imageOptions.imagePath") + shot("asset-cleared")
                     + click("field-watermark.enabled") + click("tab-basic"))
                saved = json.loads((home / "tools/image-compress.json").read_text())["config"]
                red, green, blue = map(int, saved["texture"]["color"].split("(")[1].split("/")[0].split())
                assert red > 190 and green < 70 and blue < 70
                assert saved["watermark"]["content"]["color"] is None
                assert saved["watermark"]["content"]["text"] == ""
                assert saved["watermark"]["imageOptions"]["imagePath"] == ""
                if args.controls_only:
                    raise SystemExit(0)
                source.write_bytes(args.compare[0].read_bytes())
                step(f'await app.type("{PREFIX}field-width", "2048")\n' + click("field-format")
                     + 'await app.press("text:WebP")\n' + shot("webp"))
                choose(step, helper, "pick-basic", "import-private-image", source)
                step('await app.waitUntil(() => app.texts().includes("2048 × 1152"), {timeout:45000})\n'
                     + shot("basic-reference") + f'await app.scroll("{PREFIX}config-scroll",3000)\n'
                     + click("expand-before") + shot("viewer-open")
                     + 'await app.press("id:viewer-out")\nawait app.press("id:viewer-out")\n' + shot("viewer-small")
                     + 'await app.drag("id:viewer-image",{x:80,y:-35})\n' + shot("viewer-pan")
                     + 'await app.press("id:viewer-in")\nawait app.press("id:viewer-right")\n' + shot("viewer-turn")
                     + 'await app.press("id:viewer-left")\nawait app.press("id:viewer-fit")\n' + shot("viewer-full")
                     + 'await app.press("id:viewer-close")\n' + click("expand-after") + shot("viewer-after")
                     + 'await app.keyboard.press("escape")\nawait app.waitUntil(()=>!app.count("id:viewer"))\n')
                source.write_bytes(args.compare[1].read_bytes())
                step(click("tab-compress") + f'await app.clear("{PREFIX}field-jpeg.quality")\n'
                     + f'await app.type("{PREFIX}field-jpeg.quality", "90")\n'
                     + f'await app.scroll("{PREFIX}config-scroll",2000)')
                choose(step, helper, "pick-compress", "import-private-image", source)
                step(f'await app.waitFor("{PREFIX}comparison")\nawait app.scroll("{PREFIX}config-scroll",2000)\n'
                     + shot("jpeg-reference")
                     + f'const splitX=app.layout("{PREFIX}comparison").x\nawait app.drag("{PREFIX}comparison", {{x:180}})\n'
                     + shot("jpeg-reference-drag") + f'expect(app.layout("{PREFIX}comparison").x>splitX+150).toBe(true)\n'
                     + click("split-after") + shot("viewer-split") + 'await app.press("id:viewer-close")\n')
                raise SystemExit(0)
            step("".join(click("tab-" + tab) + shot(tab) for tab in ["compress", "effects", "watermark", "texture"])
                 + click("tab-basic"))
            if args.smoke_only:
                raise SystemExit(0)
            step(f'await app.type("{PREFIX}field-width", "32")\n'
                 + f'await app.scroll("{PREFIX}config-scroll", 1000)\n')
            if args.restart_only:
                step(click("field-format") + 'await app.press("text:PNG")\nawait app.wait(500)')
            else:
                choose(step, helper, "pick-basic", "cancel-open-panel", root)
                assert list(exported.iterdir()) == []
                choose(step, helper, "pick-basic", "import-private-image", source)
                step('await app.waitUntil(() => app.texts().some(text => text.includes("32 × 16")), {timeout: 16000})\n')
                step(f'await app.scroll("{PREFIX}config-scroll", -2000)')
                step(shot("basic-result"))
                step(f'await app.scroll("{PREFIX}config-scroll", 2000)')
                choose(step, helper, "save-basic", "cancel-save-panel", root)
                assert list(exported.iterdir()) == []
                choose(step, helper, "save-basic", "export-private-image", exported)
                assert png_dimensions(await_file(exported / "flyenv-compress-test.png")) == (32, 16)
                assert source.read_bytes() == original
                print("IMG-UI-02: native Open/Save cancellation, preview and decoded export dimensions passed", flush=True)
                step(click("tab-compress") + f'await app.scroll("{PREFIX}config-scroll", 2000)')
                choose(step, helper, "pick-compress", "import-private-image", source)
                step(f'await app.waitFor("{PREFIX}comparison")\nawait app.scroll("{PREFIX}config-scroll", 2000)')
                step(shot("jpeg-result") + f'await app.drag("{PREFIX}comparison", {{x:180}})\n' + shot("jpeg-drag"))
                step(click("tab-batch"))
                choose(step, helper, "destination", "choose-private-folder", destination)
                step(click("run"))
                assert png_dimensions(await_file(destination / source.name)) == (32, 16)
                assert not (destination / broken.name).exists()
                assert source.read_bytes() == original
                print("IMG-UI-03: mixed batch produced one valid resized image and preserved the source", flush=True)
                step(click("overwrite"))
                choose(step, helper, "destination", "choose-private-folder", backup)
                step(click("run"))
                assert await_file(backup / source.name) == original
                deadline = time.monotonic() + 20
                while source.read_bytes() == original and time.monotonic() < deadline:
                    time.sleep(0.1)
                assert png_dimensions(await_file(source)) == (32, 16)
                print("IMG-UI-04: native backup folder, original-byte backup and overwritten image passed", flush=True)


    (home / "settings.json").write_text('{"locale":"en","theme":"dark","accent":"#409eff"}')
    with live_window("App.tsx", home, env=env, startup_timeout=900, background=False) as step:
        step('await app.setViewport(800, 720)\nawait app.wait(500)\nawait app.scroll("id:sidebar", 5000)\n'
             'await app.press("id:nav-tools")\nawait app.waitFor("id:tools-open-ImageCompress")\n'
             'await app.press("id:tools-open-ImageCompress")\n' + click("tab-basic") + shot("basic-800-en-dark" if args.narrow_only else "restart-800-en-dark"))
        if not args.narrow_only:
            saved = json.loads((home / "tools/image-compress.json").read_text())
            assert saved["config"]["width"] == 32
            if args.restart_only:
                step('await app.waitUntil(() => app.texts().includes("PNG"))')
                assert saved["config"]["format"] == "png"
            print("IMG-UI-05: width persisted after restart", flush=True)
        if args.restart_only:
            raise SystemExit(0)
        for tab in ("effects", "watermark", "texture"):
            enable = "" if tab == "effects" else click("field-" + tab + ".enabled")
            step(click("tab-" + tab) + enable + shot(tab + "-800-en-dark")
                 + f'await app.scroll("{PREFIX}config-scroll", 3000)')
            choose(step, helper, "pick-" + tab, "import-private-image", source)
            step(f'await app.waitFor("{PREFIX}expand-before")\nawait app.scroll("{PREFIX}config-scroll",3000)\n'
                 + shot(tab + "-preview-800-en-dark"))
            print("IMG-UI-06:", tab, "preview passed", flush=True)
