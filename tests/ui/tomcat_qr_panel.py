"""Drive only the launched Tomcat window and its private Save sheet."""
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent
HOST = "nsh-app-flyenv-native-macos-host"


def verify_selection(path):
    subprocess.run(["swift", HERE / "tomcat-finder.swift", path], check=True, timeout=20)


def verify(step, base, url, registry):
    assert base.parent == Path("/private/tmp") and base.name.startswith("flyenv-tomcat-site-")
    from nginx_window import host_pid
    pid = host_pid()
    original = registry.read_bytes()
    name = url.rsplit("/", 1)[-1] + ".png"
    assert name.startswith("drawer.test:") and name[12:-4].isdecimal()
    helper = base / "panel"
    source = (HERE / "packaged-application.swift").read_text()
    driver = base / "driver.swift"
    driver.write_text(source.replace("flyenv-qr-", "flyenv-tomcat-site-").replace("qr-code.png", name))
    decoder = base / "decode"
    for src, binary in [(driver, helper), (HERE / "http-serve-qr.swift", decoder)]:
        subprocess.run(["swiftc", src, "-o", binary], check=True, timeout=120)
    folder = base / "QR-Export"
    folder.mkdir()
    witness = folder / ("FlyEnv-Finder-Witness-" + base.name)
    witness.touch()
    out = folder / name

    def choose(action, path):
        with subprocess.Popen([helper, pid, HOST, action, path]) as panel:
            step(f'await app.hover("label:{url}")\nawait app.waitFor("id:url-qr-image")\n'
                 'await app.hover("id:url-qr-save")\nawait app.press("id:url-qr-save")\n')
            assert panel.wait(timeout=40) == 0, (action, panel.returncode)
        step('await app.wait(650)\n')
        assert registry.read_bytes() == original

    for _ in range(2):
        choose("cancel-save-panel", base)
        assert list(folder.iterdir()) == [witness]
    choose("export-qr", folder)
    assert out.is_file(), [p.name for p in folder.iterdir()]
    png = out.read_bytes()
    assert png.startswith(b"\x89PNG\r\n\x1a\n") and png[16:24] == (300).to_bytes(4, "big") * 2
    assert subprocess.check_output([decoder, out], text=True).strip() == url
    verify_selection(out)
    print("Tomcat QR cancel twice, name, 300px PNG, decoded URL, unchanged registry and Finder verified")
