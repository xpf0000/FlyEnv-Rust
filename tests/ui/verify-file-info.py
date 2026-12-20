"""AppKit production Tools, isolated input files and settings."""
import base64
import hashlib
from datetime import datetime
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from native_window import live_window, root
from node_window import application_environment

OUT = root / "docs/v1/evidence/macos/file-info"
HOST = "nsh-app-flyenv-native-macos-host"



def host_pid():
    command = subprocess.check_output(["/bin/ps", "-axo", "pid=,ppid=,command="], text=True)
    rows = [line.split(None, 2) for line in command.splitlines() if len(line.split(None, 2)) == 3]
    runners = {pid for pid, parent, args in rows if parent == str(os.getpid())
               and Path(args.split()[0]).name == "nsh" and args.split()[1:3] == ["run", "App.tsx"]}
    [pid] = [pid for pid, parent, args in rows if parent in runners
             and f"/{HOST} --dev-server " in args and "--app-id com.flyenv.native.poc" in args]
    return pid


def press(name):
    return f'await app.press("id:{name}")\n'


def run(case, base):
    narrow = case == "narrow"
    home = base / "data"
    home.mkdir()
    entries = json.loads((root / "docs/v1/INVENTORY.json").read_text())["entries"]
    visible = {i["id"][7:]: i["id"] == "module.tools" for i in entries if i["id"].startswith("module.")}
    (home / "module-visibility.json").write_text(json.dumps({"showItem": visible, "onboardingVersion": 1}))
    (home / "settings.json").write_text(json.dumps(dict(locale="zh-CN" if narrow else "en",
        theme="dark" if narrow else "light", accent="#409eff")))
    env = application_environment(base, base / "fnm", base / "nvm")
    user = base / "user"
    user.mkdir()
    env.update(HOME=str(user), ZDOTDIR=str(user), CFFIXED_USER_HOME=str(user))
    driver = base / "selection"
    if case in ("panels", "copy"):
        subprocess.run(["swiftc", Path(__file__).with_name("file-info-selection.swift"), "-o", driver], check=True)
    with live_window("App.tsx", home, env=env, startup_timeout=900, background=case not in ("panels", "copy"),
                     reject_log=("rebuilt App.tsx", "reloading", "connected, build 2", "PRIVATE KEY")) as step:
        def shot(name):
            step(f'await app.wait(350)\nawait app.screenshot("{OUT}/{case}-{name}.png")\n')

        def panel(action, path):
            step(press("fi-open") + "await app.wait(950)")
            subprocess.run([driver, host_pid(), action, path], check=True, timeout=25)
            step('await app.waitUntil(()=>app.enabled("id:fi-open"))')

        def drop(*files):
            step('await app.dropFiles("id:fi-drop",' + json.dumps([f.as_uri() for f in files]) + ')')

        def hashes(data):
            values = [hashlib.new(k, data).hexdigest() for k in ('md5', 'sha1', 'sha256', 'sha512')]
            values.append(base64.b64encode(hashlib.sha512(data).digest()).decode())
            step(f'await app.waitFor("text:{values[0]}")\nfor(const v of {json.dumps(values)}) expect(app.texts()).toContain(v)')
            print("FI04", len(data), "all five matched", flush=True)

        step('await app.setViewport(' + ('800,800' if narrow else '1200,800') + ')\nawait app.waitFor("id:nav-tools")\n'
             + press("nav-tools") + 'await app.waitFor("id:tools-search")\n' +
             ('await app.type("id:tools-search","FileInfo")\n' + press("tools-open-FileInfo") if narrow else press("tools-aside-FileInfo"))
             + 'await app.waitFor("id:fi-open")\n')
        if case in ("wide", "narrow"):
            shot("empty")
            source = Path((OUT / "original/source.txt").read_text().strip())
            info = source.stat()
            drop(source, base)
            hashes(b"abc")
            shot("result")
            step('for(const name of ["drop","open","result","SHA-512","SHA-512-Base64"]) console.log(name,app.layout("id:fi-"+name))\n'
                 'console.log(app.texts().slice(-25))\nawait app.scroll("id:fi-scroll",-3000)\nawait app.wait(250)\n'
                 'await app.scroll("id:fi-scroll",app.layout("id:fi-drop").height)')
            shot("top")
            times = [datetime.fromtimestamp(t).astimezone().isoformat(timespec="seconds")
                     for t in [info.st_birthtime, info.st_ctime, info.st_atime, info.st_mtime]]
            step(f'for(const v of {json.dumps(["3 Bytes", "3", str(source), *times])}) expect(app.texts()).toContain(v)')
            assert source.read_bytes() == b'abc'
        if case in ("panels", "copy"):
            subprocess.run([driver, host_pid()], check=True)
        if case == "copy":
            source = base / "copy.txt"
            source.write_bytes(b"abc")
            drop(source)
            step('await app.waitFor("id:fi-SHA-512")\nawait app.wait(700)\nconsole.log(app.layout("id:fi-SHA-512"))')
            subprocess.run([driver, host_pid(), "select"], check=True)
            shot("selection")
            step('await app.keyboard.press("mod+c")')
        if case == "panels":
            source = base / "FlyEnv-Input.bin"
            source.write_bytes(b'abc')
            panel("open", source)
            step(f'expect(app.texts()).toContain({json.dumps(str(source))})')
            hashes(b'abc')
            step('await app.scroll("id:fi-scroll",-3000)\nawait app.wait(500)')
            panel("cancel", source)
            step('expect(app.texts()).toContain("900150983cd24fb0d6963f7d28e17f72")')
        if case == "permission":
            source = base / "restricted"
            source.write_bytes(b"abc")
            source.chmod(0)
            try:
                assert not os.access(source, os.R_OK)
                drop(source)
                step('await app.waitFor("id:fi-error")\nexpect(app.texts()).toContain("3 Bytes")\n'
                     'expect(app.count("text:900150983cd24fb0d6963f7d28e17f72")).toBe(0)')
                shot("denied")
            finally:
                source.chmod(0o600)
            drop(source)
            hashes(b"abc")
        if case == "errors":
            missing = base / "missing"
            drop(missing)
            step('await app.waitFor("id:fi-error")\nexpect(app.count("id:fi-MD5")).toBe(0)')
            missing.touch()
            drop(missing)
            hashes(b"")
            step('expect(app.texts()).toContain("0 Bytes")')
            missing.write_bytes(b'new')
            drop(missing)
            step('await app.wait(250)\nexpect(app.texts()).toContain("0 Bytes")')
            drop(base)
            step('await app.waitFor("id:fi-error")\nexpect(app.texts()).toContain("file size")\n'
                 'expect(app.count("text:0 Bytes")).toBe(0)')
            binary = bytes(range(256)) * 1025
            source = base / "file# %.bin"
            source.write_bytes(binary)
            drop(source)
            hashes(binary)
            assert source.read_bytes() == binary
            step('expect(app.texts()).toContain("256.25 KB")')
        if case == "race":
            slow = base / "slow"
            with slow.open('wb') as f:
                f.truncate(128 * 1024**2)
            fast = base / "fast"
            fast.touch()
            drop(slow)
            step('await app.waitFor("text:128 MB")')
            drop(fast)
            hashes(b'')
            step(press("tools-favorite") + 'await app.waitFor("id:tools-aside-favorite-FileInfo")')
            drop(slow)
            step('await app.waitFor("text:128 MB")\n' + press("tools-home") + press("tools-aside-favorite-FileInfo")
                 + 'await app.waitFor("id:fi-open")\nawait app.wait(500)\nexpect(app.count("id:fi-result")).toBe(0)')
        print(case, "passed", flush=True)


for case in sys.argv[1:]:
    assert case in ("wide", "narrow", "panels", "copy", "permission", "errors", "race")
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-base64-") as work:
        run(case, Path(work).resolve())
