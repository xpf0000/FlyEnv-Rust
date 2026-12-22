"""Mailpit AppKit cold install, direct row control, error and common settings."""
import argparse
import json
from pathlib import Path
import socket
import tempfile
import time
from urllib.parse import quote

from mailpit_window import enter, frozen
from migration_probes import download_frames, no_service_footer, top_error
from native_window import live_window
from node_window import application_environment, show_node_navigation


def wait(id):
    return f'await app.waitFor("id:{id}",{{timeout:20000}})\n'


def press(id):
    return wait(id) + f'await app.press("id:{id}")\n'


def shot(name):
    return f'await app.wait(350)\nawait app.screenshot({json.dumps(str(shots/(name+".png")))})\n'


def selected(name):
    return f'await app.waitUntil(()=>app.accessibility("id:tab-{name}")?.selected===true)\n'


def install(step):
    button = "package-" + args.version
    package = owner / "packages" / ("mailpit-" + args.version)
    step(enter + wait("tab-static") + selected("versions") + wait("tab-brew")
         + 'expect(app.count("id:tab-port")).toBe(0)\n' + wait(button) + shot("catalog"))
    step(press(button) + 'await app.waitUntil(()=>app.texts().includes("下载中 0 B"))\n'
         + press("tab-service") + press("tab-versions") + press(button)
         + 'await app.waitUntil(()=>app.texts().includes("已取消"),{timeout:15000})\n' + shot("cancelled"))
    assert not package.exists()
    print("cancelled across tabs, no publication", flush=True)
    step(press(button) + download_frames(shots))
    receipt = package / ".flyenv-install.json"
    deadline = time.monotonic()+120
    while not receipt.exists() and time.monotonic()<deadline:
        time.sleep(.15)
    assert receipt.exists()
    print("published", json.loads(receipt.read_text())["sha256"], flush=True)
    step(shot("installed") + press(button) + press("version-delete-force") + press("version-delete-back")
         + press("version-delete-cancel"))
    assert receipt.exists()
    step(press(button) + press("version-delete-force") + wait("version-delete-input")
         + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
         + press("version-delete-confirm") + shot("removed"))
    assert not package.exists()


def direct(step, web):
    key = quote(str(binary),safe="")
    start, stop = "service-start-"+key, "service-stop-"+key
    step(enter + wait(start) + selected("service") + no_service_footer("Stopped") + shot("direct"))
    assert json.loads((owner/"preferences.json").read_text())["selected"] == str(binary)
    step(press(start) + top_error(str(web.getsockname()[1]), window_width=1200) + shot("error")
         + press("message-close") + wait(start))
    step(press(start) + top_error(str(web.getsockname()[1])) + 'await app.wait(6500)\n'
         + 'expect(app.count("id:message-error")).toBe(0)\n')
    web.close()
    step(press(start) + wait(stop) + wait("mailpit-open-inbox") + shot("running") + press(stop) + wait(start))
    print("occupied twice, manual and automatic dismissal, direct retry and stop", flush=True)


def frames(step):
    key = quote(str(binary),safe="")
    step(enter + wait("select-"+key) + selected("service") + 'await app.setViewport(800,800)\n'
         + wait("service-table-scroll") + shot("compact")
         + 'const x = id=>app.layout("id:service-"+id+"-heading").x\n'
         + 'const a=x("actions"), c=x("controls"), offset=x("alias")\n'
         + 'await app.scroll("id:service-table-scroll",300)\n'
         + 'await app.waitUntil(()=>x("alias") < offset-20)\n'
         + 'expect(Math.abs(x("actions")-a)).toBeLessThan(2)\n'
         + 'expect(Math.abs(x("controls")-c)).toBeLessThan(2)\n'
         + shot("scroll") + press("details-"+key) + wait("service-close-detail")
         + shot("detail") + press("service-close-detail") + 'await app.setViewport(1440,800)\n'
         + shot("wide") + press("sidebar-fold") + shot("folded") + press("sidebar-fold"))
    print("800 scroll, details and back, 1440 fold", flush=True)


def common(step):
    step(enter + press("tab-config") + wait("mailpit-config-editor") + press("tab-common")
         + wait("common-MP_MAX_MESSAGES") + shot("common"))
    step('await app.paste("id:common-MP_MAX_MESSAGES",{text:"5"})\nawait app.keyboard.press("mod+a")\n'
         'await app.paste("id:common-MP_MAX_MESSAGES",{text:"217"})\n' + press("config-save")
         + wait("notice-close") + press("notice-close") + press("tab-code") + shot("edited"))
    path = owner / "mailpit.conf"
    assert 'MP_MAX_MESSAGES=217' in path.read_text().splitlines()
    before = path.stat().st_mtime_ns
    step(press("config-save") + 'await app.wait(350)\n')
    assert before == path.stat().st_mtime_ns
    print("common immediate save 217 and no rewrite", flush=True)


parser = argparse.ArgumentParser()
parser.add_argument("mode", choices=["install", "frames", "common", "direct"])
parser.add_argument("shots",type=Path)
parser.add_argument("--bin",type=Path)
parser.add_argument("--version",default="1.35.1")
args = parser.parse_args()
shots = args.shots.resolve()
shots.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(prefix="mailpit-ui-") as tmp, socket.socket() as web:
    base = Path(tmp).resolve()
    home = base/"app"
    owner = home/"mailpit"
    home.mkdir()
    show_node_navigation(home)
    visibility = home/"module-visibility.json"
    flags = json.loads(visibility.read_text())
    flags["showItem"].update(mailpit=True,node=False)
    visibility.write_text(json.dumps(flags))
    dark = args.mode in ("install","frames")
    (home/"settings.json").write_text(json.dumps(dict(locale="zh-CN" if dark else "en",
        theme="dark" if dark else "light",accent="#409eff")))
    env = application_environment(base,base/"fnm",base/"nvm")
    env.update(HOME=str(base),ZDOTDIR=str(base))
    if args.mode != "install":
        binary = args.bin.resolve(strict=True)
        owner.mkdir()
        (owner/"initialized").touch()
        (owner/"preferences.json").write_text(json.dumps(dict(selected=str(base/"gone"),notes={},dirs=[str(binary.parent)])))
    if args.mode == "direct":
        web.bind(("127.0.0.1",0))
        web.listen()
        with socket.socket() as smtp:
            smtp.bind(("127.0.0.1",0))
            (owner/"mailpit.conf").write_text(f"MP_UI_BIND_ADDR=127.0.0.1:{web.getsockname()[1]}\n"
                                              f"MP_SMTP_BIND_ADDR=127.0.0.1:{smtp.getsockname()[1]}\n")
    with live_window("App.tsx",home,env=env,startup_timeout=900,reject_log=frozen) as step:
        if args.mode == "direct":
            direct(step,web)
        else:
            {"install":install,"common":common,"frames":frames}[args.mode](step)
