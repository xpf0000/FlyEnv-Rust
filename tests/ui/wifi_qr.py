"""WiFi stages for verify-tools-qr.py --wifi. All credentials are synthetic."""
import json


def click(name):
    return f'await app.press("id:wifi-{name}")\n'


def select(name, value, search=""):
    query = f'await app.type("id:wifi-{name}-search","{search}")\n' if search else ""
    return click(name) + query + f'await app.waitFor("role:option[{value}]")\nawait app.press("role:option[{value}]")\n'


def exercise(step, output, width, stages, home, shot, ready, decode, panel, destination):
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
        panel("cancel-save-panel", destination)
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
