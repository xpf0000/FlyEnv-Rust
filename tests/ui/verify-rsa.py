"""Registered RSA route. Run through rsa-pasteboard.swift when testing copies."""
import argparse
import json
from pathlib import Path
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--width", type=int, default=1280)
parser.add_argument("--case", choices=["layout", "controls", "navigation", "copy", "empty"], default="layout")
args = parser.parse_args()

with tempfile.TemporaryDirectory(prefix="flyenv-rsa-") as temporary:
    base = Path(temporary).resolve()
    home = base / "data"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update({"tools": True, "node": False})
    visibility.write_text(json.dumps(flags))
    (home / "settings.json").write_text(json.dumps({"locale": "zh-CN" if args.width == 800 else "en", "theme": "dark" if args.width == 800 else "light", "accent": "#409eff"}))
    env = application_environment(base, base / "fnm", base / "nvm")
    enter = (
        'await app.scroll("id:sidebar",3000)\n'
        'await app.waitFor("id:nav-tools")\n'
        'await app.press("id:nav-tools")\n'
        'await app.waitFor("id:tools-page")\n'
        'await app.waitFor("id:tools-aside-rsa-key-generator")\n'
        'await app.press("id:tools-aside-rsa-key-generator")\n'
        'await app.waitFor("id:rsa-refresh")\n'
        f'await app.setViewport({args.width},800)\n'
    )
    ready = """
        await app.waitUntil(()=>app.value("id:rsa-publicKey").startsWith("-----BEGIN PUBLIC KEY-----"))
        expect(app.value("id:rsa-privateKey").startsWith("-----BEGIN RSA PRIVATE KEY-----")).toBe(true)
    """
    with live_window("App.tsx", home, env=env, startup_timeout=900, reject_log=("BEGIN RSA PRIVATE KEY",)) as steps:
        steps(enter)
        if args.case == "layout":
            steps(ready + """
                console.log("loaded",app.layout("id:rsa-publicKey"),app.layout("id:rsa-privateKey"))
                const previous=app.value("id:rsa-publicKey")
                await app.press("id:rsa-refresh")
                expect(app.value("id:rsa-privateKey")).toBe("")
                expect(app.value("id:rsa-publicKey")).toBe("")
                """ + ready + """
                expect(previous===app.value("id:rsa-publicKey")).toBe(false)
                const pub=app.layout("id:rsa-publicKey-card")!
                const priv=app.layout("id:rsa-privateKey-card")!
                console.log("cards",pub,priv)
                """ + f'expect(pub.y===priv.y).toBe({str(args.width >= 1280).lower()})\n')
        elif args.case == "controls":
            steps(ready + """
                expect(Number(app.value("id:rsa-bits"))).toBe(2048)
                const pem=app.value("id:rsa-publicKey")
                await app.type("id:rsa-publicKey","")
                await app.keyboard.press("mod+a")
                await app.keyboard.press("backspace")
                expect(app.value("id:rsa-publicKey")===pem).toBe(true)
                await app.type("id:rsa-bits","")
                await app.keyboard.press("up")
                expect(Number(app.value("id:rsa-bits"))).toBe(2056)
                expect(app.value("id:rsa-privateKey")==="").toBe(true)
                await app.clear("id:rsa-bits")
                await app.type("id:rsa-bits","513")
                await app.keyboard.press("enter")
                await app.waitFor("text:Use a multiple of 8 from 512 to 16384.")
                await app.clear("id:rsa-bits")
                await app.type("id:rsa-bits","1024")
                await app.keyboard.press("enter")
                """ + ready + """
                expect(Number(app.value("id:rsa-bits"))).toBe(1024)
                expect(app.value("id:rsa-publicKey").length < pem.length).toBe(true)
                const top=app.layout("id:rsa-privateKey")!.y
                await app.scroll("id:rsa-scroll", 600)
                await app.wait(250)
                expect(app.layout("id:rsa-privateKey")!.y < top).toBe(true)
                await app.scroll("id:rsa-scroll", -600)
                await app.wait(250)
            """)
        elif args.case == "navigation":
            steps(ready + """
                console.log("slider",app.layout("id:rsa-slider"))
                await app.drag("id:rsa-slider",{x:-500})
                const selected=Number(app.value("id:rsa-bits"))
                expect(selected!==2048 && selected%8===0).toBe(true)
                await app.press("id:tools-favorite")
                await app.waitFor("id:tools-aside-favorite-rsa-key-generator")
                await app.press("id:tools-home")
                await app.type("id:tools-search","RSA")
                await app.press("id:tools-open-rsa-key-generator")
                """ + ready + """
                expect(Number(app.value("id:rsa-bits"))).toBe(selected)
            """)
        elif args.case == "copy":
            import subprocess
            def read_board():
                return subprocess.check_output(["/usr/bin/pbpaste"])
            steps(ready + 'await app.press("id:rsa-copy-publicKey")\nawait app.wait(250)')
            public = read_board()
            assert public.startswith(b"-----BEGIN PUBLIC KEY-----\r\n")
            steps('await app.press("id:rsa-copy-privateKey")\nawait app.wait(250)')
            private = read_board()
            assert private.endswith(b"-----END RSA PRIVATE KEY-----\r\n")
            check = subprocess.run(["/usr/bin/openssl", "rsa", "-pubout"], input=private,
                                   capture_output=True, check=True)
            assert check.stdout.replace(b"\n", b"\r\n") == public
            print("Both clipboard PEMs match")
            steps('await app.press("id:rsa-refresh")\nawait app.press("id:rsa-copy-publicKey")\nawait app.wait(150)')
            assert not read_board()
        elif args.case == "empty":
            steps('await app.press("id:rsa-refresh")\nawait app.screenshot("' +
                  str(base / "empty.png") + '")\nexpect(app.value("id:rsa-privateKey")==="").toBe(true)')
            (Path("docs/v1/evidence/macos/rsa-key-generator") / f"app-{args.width}.png").write_bytes(
                (base / "empty.png").read_bytes())
        for path in home.rglob("*"):
            if path.is_file() and not path.is_symlink():
                assert b"BEGIN RSA PRIVATE KEY" not in path.read_bytes()
