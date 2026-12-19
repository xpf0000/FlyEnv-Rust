"""Exercise the migrated Hash Text tool in its normal macOS Tools window."""
import argparse
from pathlib import Path
import json
import subprocess
import tempfile
import time

from native_window import live_window, root
from node_window import application_environment

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path)
parser.add_argument("--width", type=int, choices=[800, 1200], default=1200)
parser.add_argument("--zh-dark", action="store_true")
args = parser.parse_args()


def shot(name):
    if args.screenshots_dir is None:
        return ""
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    path = (args.screenshots_dir / f"hash-text-{args.width}-{name}.png").resolve()
    return f"await app.screenshot({json.dumps(str(path))})\n"


def choose_encoding(label):
    return ("await app.press(\"id:hash-text-encoding\")\n"
            f"await app.press({json.dumps('role:option[' + label + ']')})\n")


def verify_system_clipboard(steps):
    previous = subprocess.check_output(["/usr/bin/pbpaste"])
    expected = b"kAFQmDzST7DWlj99KOF_cg"
    try:
        steps('await app.press("id:hash-text-copy-md5")\n')
        deadline = time.monotonic() + 5
        while time.monotonic() < deadline:
            if subprocess.check_output(["/usr/bin/pbpaste"]) == expected:
                break
            time.sleep(0.05)
        assert subprocess.check_output(["/usr/bin/pbpaste"]) == expected, "macOS pasteboard did not receive the selected digest"
    finally:
        subprocess.run(["/usr/bin/pbcopy"], input=previous, check=True)


with tempfile.TemporaryDirectory(prefix="flyenv-hash-text-appkit-") as temporary:
    base = Path(temporary).resolve()
    home = base / "data"
    home.mkdir()
    entries = json.loads((root / "docs/v1/INVENTORY.json").read_text())["entries"]
    visible = {item["id"].split(".", 1)[1]: False for item in entries
               if item["id"].startswith("module.")}
    visible["tools"] = True
    (home / "module-visibility.json").write_text(json.dumps({"showItem": visible, "onboardingVersion": 1}))
    if args.zh_dark:
        (home / "settings.json").write_text(json.dumps({"locale": "zh-CN", "theme": "dark", "accent": "#409eff"}))
    env = application_environment(base, base / "fnm", base / "nvm")
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(f'await app.setViewport({args.width},600)\n'
              f'expect(app.window("main").state()?.contentBounds.size).toEqual({{width:{args.width},height:600}})\n'
              'await app.waitFor("id:nav-tools")\nawait app.press("id:nav-tools")\n'
              'await app.waitFor("id:tools-open-HashText")\n'
              'await app.press("id:tools-open-HashText")\n'
              'await app.waitFor("id:hash-text-input")\n'
              'await app.waitUntil(()=>app.value("id:hash-text-result-md5")==="d41d8cd98f00b204e9800998ecf8427e")\n')
        if args.zh_dark:
            steps('expect(app.accessibility("id:hash-text-input")?.label).toBe("Your text to hash:")\n'
                  + shot("empty-zh-dark"))
            print(f"Hash Text Chinese dark state rendered at {args.width} points.")
            raise SystemExit(0)
        steps('await app.paste("id:hash-text-input",{text:"abc"})\n'
              'await app.waitUntil(()=>app.value("id:hash-text-result-md5")==="900150983cd24fb0d6963f7d28e17f72")\n'
              + shot("hex-abc"))
        steps(choose_encoding("Binary (base 2)")
              + 'const asBinary=hex=>hex.match(/../g).map(byte=>Number.parseInt(byte,16).toString(2).padStart(8,"0")).join("")\n'
              + 'expect(app.value("id:hash-text-result-sha1")).toBe(asBinary("a9993e364706816aba3e25717850c26c9cd0d89d"))\n'
              + 'expect(app.value("id:hash-text-result-sha256")).toBe(asBinary("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"))\n'
              + 'expect(app.value("id:hash-text-result-sha224")).toBe(asBinary("23097d223405d8228642a477bda255b32aadbce4bda0b3f7e36c9da7"))\n'
              + 'expect(app.value("id:hash-text-result-sha512")).toBe(asBinary("ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"))\n'
              + 'expect(app.value("id:hash-text-result-sha384")).toBe(asBinary("cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7"))\n'
              + 'expect(app.value("id:hash-text-result-sha3")).toBe(asBinary("18587dc2ea106b9a1563e32b3312421ca164c7f1f07bc922a9c83d77cea3a1e5d0c69910739025372dc14ac9642629379540c17e2a65b19d77aa511a9d00bb96"))\n'
              + 'expect(app.value("id:hash-text-result-ripemd160")).toBe(asBinary("8eb208f7e05d987a9b044a8e98c6b087f15a0bfc"))\n'
              + 'expect(app.value("id:hash-text-result-md5")).toBe(asBinary("900150983cd24fb0d6963f7d28e17f72"))\n'
              + 'await app.scroll("id:hash-text-scroll",500)\n'
              + 'expect(app.value("id:hash-text-result-sha3")).toBe(asBinary("18587dc2ea106b9a1563e32b3312421ca164c7f1f07bc922a9c83d77cea3a1e5d0c69910739025372dc14ac9642629379540c17e2a65b19d77aa511a9d00bb96"))\n'
              + 'expect(app.value("id:hash-text-result-ripemd160")).toBe(asBinary("8eb208f7e05d987a9b044a8e98c6b087f15a0bfc"))\n'
              + shot("binary-abc")
              + 'await app.scroll("id:hash-text-scroll",-500)\n')
        steps(choose_encoding("Hexadecimal (base 16)")
              + 'expect(app.value("id:hash-text-result-md5")).toBe("900150983cd24fb0d6963f7d28e17f72")\n'
              + shot("hex-restored-abc"))
        steps(choose_encoding("Base64 (base 64)")
              + 'expect(app.value("id:hash-text-result-md5")).toBe("kAFQmDzST7DWlj99KOF/cg==")\n')
        steps(choose_encoding("Base64url (base 64 with url safe chars)")
              + 'expect(app.value("id:hash-text-result-md5")).toBe("kAFQmDzST7DWlj99KOF_cg")\n'
              + shot("base64url-abc"))
        verify_system_clipboard(steps)
        print(f"Hash Text macOS UI matched eight algorithms and four encodings at {args.width} points.")
