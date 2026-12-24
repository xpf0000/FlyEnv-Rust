"""macOS desktop delta for Http Serve. Use a foreground session with Accessibility."""
import argparse
from importlib import import_module
from pathlib import Path
from subprocess import check_output, Popen, run
from tempfile import TemporaryDirectory
from urllib.parse import urlsplit

from migration_probes import top_error
from native_window import live_window
from nginx_window import host_pid
from node_window import application_environment

ui = import_module("verify-http-serve")
HERE = Path(__file__).parent
HOST = "nsh-app-flyenv-native-macos-host"


def verify(base, output, stages):
    home = base / "data"
    ui.configure(home, "en", "light")
    user = base / "user"
    user.mkdir()
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(user), CFFIXED_USER_HOME=str(user), ZDOTDIR=str(user), LANG="en_US.UTF-8")
    site = base / ("Share-" + base.name)
    site.mkdir()
    body = f"<title>{site.name}</title>Http Serve desktop".encode()
    (site / "index.html").write_bytes(body)
    desktop = base / "desktop"
    run(["swiftc", HERE / "http-serve-desktop.swift", "-o", desktop], check=True)
    failures = []

    def check(stage, action):
        if stage in stages:
            try:
                action()
                print("PASS", stage, flush=True)
            except Exception as error:
                print("FAIL", stage, repr(error), flush=True)
                failures.append(stage)

    with live_window("App.tsx", home, env=env, background=False,
                     startup_timeout=1800, reject_log=("rebuilt App.tsx",)) as step:
        pid = host_pid()
        print("AppKit PID", pid, flush=True)
        step(ui.viewport(1200, 800) + ui.ENTER + ui.wait(ui.EMPTY) + ui.wait("id:nav-httpserver"))
        if "frame" in stages:
            step(ui.screenshot(output, "desktop-empty"))

        def drive(action, target):
            run([desktop, pid, action, target], check=True, timeout=45)

        def drag():
            drive("focus", site)
            run(["open", "-R", site], check=True)
            drive("drag", site)
            step(ui.wait(ui.control(site, "stop"), timeout=8000))

        check("drag", drag)
        if "drag" not in stages or "drag" in failures:
            step(ui.drop(site) + ui.wait(ui.control(site, "stop")))
        ui.check_preferences(home, site)
        url, = ui.report(step)
        port = urlsplit(url).port
        assert ui.listener(port, home) == int(pid) and ui.fetch(port, "/")[2] == body
        print("HTTP", url, "PID and content verified", flush=True)

        def path():
            drive("absent", site)
            step(ui.press(ui.control(site, "folder")))
            drive("path", site)

        def browser():
            step(ui.press("label:" + url))
            drive("browser", site)

        check("path", path)
        check("browser", browser)
        folder = base / "QR-Export"
        folder.mkdir()
        png = folder / f"localhost-{port}.png"
        helper = base / "panels"
        driver = base / "driver.swift"
        # Restrict the shared AX helper to this fixture and its generated file name.
        source = (HERE / "packaged-application.swift").read_text().replace("qr-code.png", png.name)
        source = source.replace('["QR-Export", "data"]', f'["QR-Export", "data", "{site.name}"]')
        source = source.replace('case "export-qr",', 'case "export-qr-last", "export-qr",')
        driver.write_text(source.replace("let navigation = showInSavePanel(folder)", """
    if action == "export-qr-last" {
        var current: AXUIElement?
        guard waitFor({
            current = filePanel(accepting: ["Save"])
            return current != nil
        }), let current, let cancel = cancelButton(in: current) else { return 22 }
        let retained = panelShowsFolder(current, folder)
        print("Last folder preserved in next panel", retained)
        guard AXUIElementPerformAction(cancel, "AXPress" as CFString) == .success else { return 23 }
        return retained ? 0 : 24
    }
    let navigation = showInSavePanel(folder)"""))
        decoder = base / "decode"
        for source, binary in [(driver, helper), (HERE / "http-serve-qr.swift", decoder)]:
            run(["swiftc", source, "-o", binary], check=True)

        def choose(action, target, *, reopen=True, after=""):
            if reopen:
                drive("focus", site)
                step(f'await app.hover("{ui.TOOLBAR}")\n' + ui.wait(ui.QR, gone=True) +
                     f'await app.hover("label:{url}")\n' + ui.wait(ui.QR) +
                     'await app.hover("id:url-qr-save")\n')
            with Popen([helper, pid, HOST, action, target]) as panel:
                if reopen:
                    step(ui.press("id:url-qr-save") + after)
                assert panel.wait(timeout=35) == 0, (action, panel.returncode)
            step("await app.wait(700)\n")
            ui.check_preferences(home, site)

        def decode(file):
            data = file.read_bytes()
            assert data.startswith(b"\x89PNG\r\n\x1a\n") and data[16:24] == (300).to_bytes(4, "big") * 2
            assert check_output([decoder, file], text=True).strip() == url
            print("Vision decoded 300px", file.name, url, flush=True)
            drive("selection", file)

        def cancel():
            for _ in range(2):
                choose("cancel-save-panel", base)
                assert not list(folder.iterdir())

        def save():
            choose("export-qr", folder)
            decode(png)

        def overwrite():
            png.write_bytes(b"unchanged")
            choose("export-qr-Cancel", folder)
            assert png.read_bytes() == b"unchanged"
            choose("cancel-save-panel", base, reopen=False)
            choose("export-qr-Replace", folder)
            decode(png)

        def same():
            file = site / png.name
            choose("export-qr", site)
            decode(file)
            before = file.read_bytes()
            assert ui.fetch(port, "/" + png.name)[2] == before
            for _ in range(2):
                choose("export-qr-last", site)
                assert file.read_bytes() == before

        def failure():
            choose("export-qr", home, after=top_error("Operation failed", window_width=1200) + ui.contains("Save managed documents")
                 + 'await app.hover("id:message-error")\nawait app.wait(3200)\n'
                 + top_error("Operation failed"))
            assert not (home / png.name).exists()

        def recovery():
            failure()
            step(ui.press("id:message-close") + ui.wait("id:message-error", gone=True))
            failure()
            step('await app.hover("id:http-serve-stop")\nawait app.wait(1800)\n'
                 + 'expect(app.count("id:message-error")).toBe(1)\n'
                 + ui.wait("id:message-error", gone=True, timeout=2800))
            choose("export-qr-new", folder)
            decode(folder / "FlyEnv-Created-Config" / png.name)

        for case in [cancel, save, overwrite, same, recovery]:
            check(case.__name__, case)
        assert (site / "index.html").read_bytes() == ui.fetch(port, "/")[2] == body
        ui.exit_app(step, "Confirm")
    ui.closed(port)
    assert not failures, failures


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--stages", nargs="+",
                        default=["frame", "drag", "path", "browser", "cancel", "save", "overwrite", "same", "recovery"])
    args = parser.parse_args()
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-qr-", dir="/tmp") as temp:
        verify(Path(temp).resolve(), args.screenshots_dir.resolve(), args.stages)
