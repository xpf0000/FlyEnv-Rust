"""WiFi stages for verify-tools-qr.py --wifi. All credentials are synthetic."""
import json


def click(name):
    return f'await app.press("id:wifi-{name}")\n'


def select(name, value, search=""):
    query = f'await app.type("id:wifi-{name}-search","{search}")\n' if search else ""
    return click(name) + query + f'await app.waitFor("role:option[{value}]")\nawait app.press("role:option[{value}]")\n'


def exercise(step, output, width, stages, home, shot, ready, decode, panel, destination, reveal):
    empty = ('await app.wait(350)\nexpect(app.count("id:qr-preview")).toBe(0)\n'
             'expect(app.count("id:qr-save")).toBe(0)\n')
    down = 'await app.scroll("id:wifi-scroll",1200)\nawait app.wait(450)\n'
    up = 'await app.scroll("id:wifi-scroll",-1200)\nawait app.wait(450)\n'
    payload = "WIFI:S:Lab;T:WPA;P:sample123;;"
    if "default" in stages:
        title = "WiFi QR Code Generator" if width == 1200 else "WiFi二维码生成"
        step(empty + shot(output, f"empty-{width}") +
             f'expect(app.texts().includes("{title}")).toBe(true)\n'
             'expect(app.texts().includes("WPA/WPA2")).toBe(true)\n'
             'expect(app.layout("id:wifi-card")!.height).toBe(462)\n'
             f'expect(app.layout("id:wifi-card")!.x).toBe({575 if width == 1200 else 100})\n'
             f'expect(app.layout("id:wifi-card")!.width).toBe({570 if width == 1200 else 645})\n'
             'expect(app.layout("id:wifi-card")!.y).toBe(152)\n'
             'console.log(JSON.stringify(app.layout("id:wifi-card")))\n')
        print("WQ1.empty", width, "PASS", flush=True)
    step('await app.type("id:wifi-ssid","Lab")\nawait app.type("id:wifi-password","sample123")\n' + ready)
    if "default" in stages:
        step(shot(output, f"valid-{width}") +
             'expect(app.layout("id:wifi-card")!.height).toBe(698)\n'
             'expect(app.layout("id:qr-preview")!.width).toBe(192)\n')
        decode(output / f"valid-{width}.png", payload)
        print("WQ3.valid", width, "PASS", flush=True)
    if "export" in stages:
        step(down + 'expect(app.layout("id:qr-save")!.clipped).toBe(false)\n')
        path = destination / "qr-code.png"
        panel("cancel-save-panel", destination.parent)
        assert not path.exists()
        print("WQ4.cancel PASS", flush=True)
        panel("export-qr", home)
        step(shot(output, "failure") + 'expect(app.texts().some(t=>t.includes("Save managed documents"))).toBe(true)\n')
        assert not (home / "qr-code.png").exists()
        print("WQ4.reject PASS", flush=True)
        panel("export-qr", destination)
        step('await app.wait(700)\n')
        assert path.read_bytes()[16:24] == (1024).to_bytes(4, "big") * 2
        decode(path, payload)
        (output / path.name).write_bytes(path.read_bytes())
        reveal(path)
        print("WQ4.save PASS", flush=True)
        step(up)
    if "eap" in stages:
        step(select("encryption", "WPA2-EAP") + empty + shot(output, f"eap-{width}"))
        print("WQ2.eap empty PASS", flush=True)
        step(select("method", "PEAP", "pea") + 'await app.type("id:wifi-identity","guest")\n' + empty)
        step('await app.scroll("id:wifi-scroll",200)\nawait app.wait(400)\n'
             + select("phase", "MSCHAPV2", "ms") + ready + down + shot(output, "peap"))
        decode(output / "peap.png", "WIFI:S:Lab;T:WPA2-EAP;P:sample123;E:PEAP;PH2:MSCHAPV2;I:guest;;")
        print("WQ2.peap PASS", flush=True)
        step(click("anonymous") + ready + down + shot(output, "anon"))
        decode(output / "anon.png", "WIFI:S:Lab;T:WPA2-EAP;P:sample123;E:PEAP;PH2:MSCHAPV2;A:anon;;")
        print("WQ2.anon PASS", flush=True)
    if "personal" in stages:
        step(click("encryption") + 'await app.keyboard.press("escape")\n' +
             'expect(app.texts().includes("WPA/WPA2")).toBe(true)\n' +
             click("reveal") + shot(output, "revealed") + click("hidden") +
             select("encryption", "No password") + ready +
             'expect(app.count("id:wifi-password")).toBe(0)\n' + shot(output, "open"))
        decode(output / "open.png", "WIFI:S:Lab;;")
        print("WQ2.open PASS", flush=True)
        step(select("encryption", "WEP") + ready + shot(output, "wep"))
        decode(output / "wep.png", "WIFI:S:Lab;T:WEP;P:sample123;H:true;")
        print("WQ2.wep PASS", flush=True)
    if "input" in stages:
        step('await app.clear("id:wifi-ssid")\n' + empty +
             'await app.compose("id:wifi-ssid","fei")\n' + empty +
             'await app.compose("id:wifi-ssid","")\n'
             'await app.paste("id:wifi-ssid",{text:"a".repeat(3000)})\n'
             'await app.waitFor("id:qr-error")\nexpect(app.enabled("id:qr-save")).toBe(false)\n'
             + shot(output, "overflow") + 'await app.clear("id:wifi-ssid")\n'
             'await app.paste("id:wifi-ssid",{text:"飞;行"})\n' + ready + shot(output, "unicode"))
        decode(output / "unicode.png", r"WIFI:S:飞\;行;T:WPA;P:sample123;;")
        print("WQ3.input PASS", flush=True)
    if "colors" in stages:
        step('await app.press("id:qr-foreground")\nawait app.drag("id:picker-area",{x:85,y:25})\n'
             'await app.drag("id:picker-alpha",{x:80,y:0})\n' + shot(output, "alpha") +
             'await app.keyboard.press("escape")\nawait app.press("id:qr-foreground")\n'
             'await app.press("id:picker-clear")\nawait app.press("id:qr-background")\n'
             'await app.drag("id:picker-area",{x:-110,y:-85})\nawait app.press("id:picker-ok")\n'
             + shot(output, "color") + 'await app.press("id:qr-background")\n'
             'await app.press("id:picker-clear")\n' + ready + shot(output, "reset"))
        decode(output / "reset.png", payload)
        print("WQ3.colors PASS", flush=True)
    if "navigation" in stages:
        step('await app.press("id:tools-favorite")\nawait app.wait(500)\n'
             'await app.press("id:tools-home")\nawait app.waitFor("id:tools-featured-wifi-qr-code-generator")\n'
             'await app.press("id:tools-featured-wifi-qr-code-generator")\n' + empty +
             'expect(app.value("id:wifi-password")).toBe("")\nexpect(app.value("id:wifi-ssid")).toBe("")\n'
             'await app.press("id:tools-home")\nawait app.press("id:tools-aside-wifi-qr-code-generator")\n'
             'await app.waitFor("id:wifi-ssid")\n')
        assert json.loads(next(home.rglob("app.tools.json")).read_text())["like"] == ["wifi-qr-code-generator"]
        assert all(b"sample123" not in p.read_bytes() for p in home.rglob("*") if p.is_file())
        print("WQ1.navigation PASS", flush=True)
    if "drag" in stages:
        step(down + """
const card = app.layout("id:wifi-card")!
const preview = app.layout("id:qr-preview")!
for (const color of ["foreground", "background"]) {
  await app.press("id:qr-" + color)
  await app.waitFor("id:picker-area")
  for (const x of [90, -80, 110]) {
    await app.drag("id:picker-area", {x, y: 25})
    const current = app.layout("id:wifi-card")!
    console.log("drag", color, x, card.height, current.height, card.y, current.y)
    expect(current.height).toBe(card.height)
    expect(current.y).toBe(card.y)
    expect(app.layout("id:qr-preview")!.y).toBe(preview.y)
    expect(app.layout("id:qr-preview")!.height).toBe(192)
  }
  await app.press("id:picker-clear")
  await app.waitUntil(() => app.enabled("id:qr-save"))
  expect(app.layout("id:wifi-card")!.y).toBe(card.y)
}
""" + shot(output, "drag"))
        decode(output / "drag.png", payload)
        print("WQ3.drag PASS", flush=True)
