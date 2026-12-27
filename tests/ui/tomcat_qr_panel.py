"""Drive only the launched Web or Tomcat Site window and its private Save sheet."""
from pathlib import Path
import json
import subprocess

HERE = Path(__file__).resolve().parent
HOST = "nsh-app-flyenv-native-macos-host"


def verify_selection(path):
    subprocess.run(["swift", HERE / "tomcat-finder.swift", path], check=True, timeout=20)


def verify(step, base, url, registry, *, web=False):
    prefix = "flyenv-host-row-" if web else "flyenv-tomcat-site-"
    assert base.parent == Path("/tmp").resolve() and base.name.startswith(prefix)
    from nginx_window import host_pid
    pid = host_pid()
    original = registry.read_bytes()
    name = url.rsplit("/", 1)[-1] + ".png"
    if web:
        assert url == "http://shop.test:18080"
    else:
        assert name.startswith("drawer.test:") and name[12:-4].isdecimal()
    helper = base / "panel"
    source = (HERE / "packaged-application.swift").read_text()
    driver = base / "driver.swift"
    driver.write_text(source.replace("flyenv-qr-", prefix).replace("qr-code.png", name))
    decoder = base / "decode"
    for src, binary in [(driver, helper), (HERE / "http-serve-qr.swift", decoder)]:
        subprocess.run(["swiftc", src, "-o", binary], check=True, timeout=120)
    folder = base / "QR-Export"
    folder.mkdir()
    out = folder / name
    step(f'''const cell=app.layout("label:{url}")
await app.screenshot({json.dumps(str(base / "url-"))}+Math.round(cell.x+cell.width/2)+"-"+Math.round(cell.y+cell.height/2)+".png")''')
    shot, = base.glob("url-*.png")

    def choose(action, path):
        coords = "\n".join(shot.stem.split("-")[1:]) + "\n"
        with subprocess.Popen([helper, pid, HOST, action, path]) as panel:
            try:
                subprocess.run([helper, pid, HOST, "press-site-qr", base], input=coords, text=True, check=True, timeout=15)
                assert panel.wait(timeout=40) == 0, (action, panel.returncode)
            finally:
                if panel.poll() is None:
                    panel.terminate()
        step('await app.wait(650)\n')
        assert registry.read_bytes() == original

    for _ in range(2):
        choose("cancel-save-panel", base)
        assert not list(folder.iterdir())
    choose("export-qr", folder)
    assert out.is_file(), [p.name for p in folder.iterdir()]
    png = out.read_bytes()
    assert png.startswith(b"\x89PNG\r\n\x1a\n") and png[16:24] == (300).to_bytes(4, "big") * 2
    assert subprocess.check_output([decoder, out], text=True).strip() == url
    subprocess.run([helper, pid, HOST, "verify-qr-reveal", out], check=True, timeout=25)
    choose("verify-site-save-folder", folder)
    assert out.read_bytes() == png and not out.is_symlink()
    print("PASS", "Web" if web else "Tomcat",
          "QR cancel twice, name, 300px PNG, decoded URL, unchanged registry, Finder and next directory")
