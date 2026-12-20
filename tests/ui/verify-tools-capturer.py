"""Isolated AppKit capture. Persist only FlyEnv UI screenshots, never the desktop."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import threading
from native_window import live_window
from node_window import application_environment, show_node_navigation

def host_pid():
    rows = [line.split(None, 2) for line in subprocess.check_output(["ps","-axo","pid=,ppid=,command="],text=True).splitlines()]
    runners = {p for p,parent,cmd in rows if parent == str(os.getpid()) and "nsh run App.tsx" in cmd}
    return next(p for p,parent,cmd in rows if parent in runners and "flyenv-native-macos-host" in cmd)

def wait_for(path):
    for _ in range(100):
        if path.is_file():
            return json.loads(path.read_text()) if path.suffix == ".json" else path.read_bytes()
        time.sleep(.1)
    raise AssertionError(path)

def press(name):
    return f'await app.press("id:capturer-{name}")\nawait app.wait(400)\n'

def run(base, mode):
    home=base/"data"
    home.mkdir(exist_ok=True)
    show_node_navigation(home)
    flags=home/"module-visibility.json"
    obj=json.loads(flags.read_text())
    obj["showItem"].update(node=False,tools=True)
    flags.write_text(json.dumps(obj))
    narrow=mode=="dark"
    (home/"settings.json").write_text(json.dumps({"locale":"zh-CN" if narrow else "en","theme":"dark" if narrow else "light","accent":"#409eff"}))
    config=home/"tools"/"capturer.json"
    dest=base/"output"
    if mode in ("export","as","window","expired","hide","mask") and (not config.exists() or mode=="expired"):
        config.parent.mkdir(exist_ok=True)
        (config.parent/"initialized").touch()
        config.write_text(json.dumps(dict(key=[],name="{index}",dir=str(dest),trialStartTime=1 if mode=="expired" else int(time.time()))))
    helper=base/"driver"
    env=application_environment(base,base/"fnm",base/"nvm")
    with live_window("App.tsx",home,env=env,background=False,startup_timeout=700) as step:
        pid=host_pid()
        print("host",pid,mode,flush=True)
        def drive(*args):
            subprocess.run([helper,pid,*args],check=True)
        if mode=="restart":
            time.sleep(1)
            drive("hotkey")
            drive("cancel")
            time.sleep(.5)
            drive("absent")
            print("C2 startup hotkey and Escape OK",flush=True)
            return
        width=800 if narrow else 1200
        shot=Path(__file__).resolve().parents[2]/"docs/v1/evidence/macos/tools-capturer"/f"rust-{width}.png"
        step(f'await app.setViewport({width},800)\n'+"""
await app.wait(500)
await app.scroll("id:sidebar",3000)
await app.waitFor("id:nav-tools")
await app.press("id:nav-tools")
await app.waitFor("id:tools-open-Capturer")
await app.press("id:tools-open-Capturer")
await app.waitFor("id:capturer-name")
await app.wait(500)
""")
        if mode in ("dark","light"):
            step('expect(app.value("id:capturer-name")).toBe("flyenv-capturer-{timestamp}")\n'+f'await app.screenshot({json.dumps(str(shot))})\n')
            if not narrow:
                step('await app.press("id:tools-favorite")\nawait app.waitFor("label:Remove from Favorites")')
            print("C1 page OK",flush=True)
            return
        def panel(action,path):
            return subprocess.Popen([base/"panels",pid,"nsh-app-flyenv-native-macos-host",action,path])
        if mode=="folder":
            folder=base/"FlyEnv-Positive-Output"
            folder.mkdir()
            for action,path in [("choose-private-folder",folder),("cancel-open-panel",base)]:
                with panel(action,path) as proc:
                    step(press("choose"))
                    assert proc.wait(timeout=30)==0
                step(f'expect(app.value("id:capturer-dir")).toBe({json.dumps(str(folder))})')
            print("C1 directory choose and cancel OK",flush=True)
            return
        if mode=="expired":
            step('expect(app.texts().includes("Screenshot")).toBe(true)\n'+press("capture"))
            drive("absent")
            assert wait_for(config)["trialStartTime"]==1
            step('await app.press("id:capturer-hide")\nawait app.wait(500)')
            drive("absent")
            print("C3 expired both buttons OK",flush=True)
            return
        if mode=="clear":
            step(press("clear")+press("save"))
            assert wait_for(config)["key"]==[]
            drive("hotkey")
            time.sleep(1)
            drive("absent")
            print("C2 unregistered OK",flush=True)
            return
        if mode=="record":
            step('await app.hover("id:capturer-shortcut")\nawait app.wait(450)')
            drive("record")
            step('await app.wait(300)\nawait app.hover("id:capturer-save")\n'+press("save"))
            print(wait_for(config),flush=True)
            assert wait_for(config)["key"]==["Shift","Control","Alt","S"]
            return
        if mode=="start":
            step(f'await app.type("id:capturer-dir",{json.dumps(str(dest))})\nawait app.clear("id:capturer-name")\n'+press("index")+press("save"))
            assert wait_for(config)["name"]=="{index}"
        if mode=="start":
            threading.Timer(3,lambda: drive("enter")).start()
        step(press("hide" if mode=="hide" else "capture"))
        if mode=="start":
            time.sleep(1)
            print(wait_for(config),flush=True)
            if not wait_for(config)["trialStartTime"]:
                step('console.log(app.texts().slice(-20))')

            assert wait_for(config)["trialStartTime"]>0
            print("C3 trial OK",flush=True)
        if mode=="hide":
            drive("hide")
            return
        if mode=="mask":
            expected=len(list(dest.glob("*.png")))+1
            drive("mask")
            file=dest/f"{expected}.png"
            wait_for(file)
            drive("check",file)
            drive("pixels",file)
            print("C6 solid green mask PNG and clipboard OK",flush=True)
            return
        if mode=="window":
            expected=len(list(dest.glob("*.png")))+1
            drive("window")
            file=dest/f"{expected}.png"
            png=wait_for(file)
            assert int.from_bytes(png[16:20],"big")==2400 and int.from_bytes(png[20:24],"big")==1600
            drive("check",file)
            print("C5 window image OK",flush=True)
            return
        if mode=="as":
            drive("clear")
            before=set(dest.glob("*.png"))
        if mode=="export":
            folder=base/"FlyEnv-Positive-Export"
            folder.mkdir()
            drive("saveAs")
            assert panel("export-private-image",folder).wait(timeout=30)==0
            for _ in range(80):
                if list(folder.glob("flyenv-capturer-*.png")): break
                time.sleep(.1)
            [file]=folder.glob("flyenv-capturer-*.png")
            drive("check",file)
            print("C7 save as confirmed OK",flush=True)
            return
        drive("saveAs" if mode=="as" else "save")
        time.sleep(1)
        if mode=="as":
            assert panel("cancel-save-panel",base).wait(timeout=30)==0
            time.sleep(.5)
            drive("clipboard")
            assert set(dest.glob("*.png"))==before
            print("C7 save as cancel OK",flush=True)
            return
        path=dest/"1.png"
        png=wait_for(path)
        assert png.startswith(b"\x89PNG") and int.from_bytes(png[16:20],"big")==540*2
        drive("check",path)
        print("C4-7 export OK",len(png),flush=True)

with tempfile.TemporaryDirectory(dir="/tmp",prefix="flyenv-image-test-") as tmp:
    root=Path(tmp).resolve()
    driver=root/"driver"
    subprocess.run(["swiftc",Path(__file__).with_name("capturer-macos.swift"),"-o",driver],check=True)
    subprocess.run(["swiftc",Path(__file__).with_name("packaged-application.swift"),"-o",root/"panels"],check=True)
    backup=root/"clipboard"
    subprocess.run([driver,"0","backup",backup],check=True)
    try:
        for mode in sys.argv[1:] or ["light","dark","start","window","as","export","hide","record","restart","clear","folder","expired"]:
            run(root,mode)
    finally:
        subprocess.run([driver,"0","restore",backup],check=True)
