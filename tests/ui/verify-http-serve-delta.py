"""Http Serve AppKit checks for the live network list, overflow, and failure recovery."""
from http.client import HTTPConnection
from importlib import import_module
from pathlib import Path
from subprocess import check_output
from tempfile import TemporaryDirectory
from urllib.parse import urlsplit
import argparse
import re

from migration_probes import no_service_footer
from native_window import live_window
from node_window import application_environment

ui = import_module("verify-http-serve")


def verify_links(step, home, rows, *, network):
    urls = ui.report(step)
    assert len(urls) == len(rows), urls
    ports = [urlsplit(url).port for url in urls]
    assert len(set(ports)) == len(rows)
    owner = ui.listener(ports[0], home)
    # Only send fixture requests to addresses assigned to this machine.
    lines = check_output(["ifconfig"], text=True).splitlines()
    physical = set()
    for line in lines:
        if line and not line[0].isspace():
            device = line.split(":")[0]
        if line.strip().startswith("inet ") and re.fullmatch(r"en\d+", device):
            physical.add(line.split()[1])
    assert physical
    for path, port in zip(rows, ports):
        assert ui.listener(port, home) == owner
        expected = (path / "index.html").read_bytes()
        assert ui.fetch(port, "/")[2] == expected
        step(f"""
const links = app.texts().filter(value => value.startsWith("http://") && value.endsWith(":{port}/"))
expect(links[0]).toBe("http://localhost:{port}/")
expect(links.slice(1).sort()).toEqual({ui.js(sorted(f"http://{ip}:{port}/" for ip in physical))})
""")
        if not network:
            continue
        for i, ip in enumerate(sorted(physical)):
            print("owned HTTP probe", port, "interface", i, flush=True)
            client = HTTPConnection(ip, port, timeout=12)
            try:
                client.request("GET", "/")
                response = client.getresponse()
                assert response.status == 200 and response.read() == expected
                assert all(response.getheader(name) == "*" for name in ui.CORS)
            finally:
                client.close()
    print("LAN PASS" if network else "Link labels and loopback PASS", len(physical), "physical IPv4 addresses per row, PID", owner, "ports", ports, flush=True)
    return ports


def overflow(step, home, paths, ordinary, *, network):
    step(ui.viewport(800, 600) + ui.drop(ordinary, *paths, paths[0]) +
         ui.wait(ui.control(paths[0], "stop")) + ui.row_order(*paths) + no_service_footer("Stopped"))
    ui.check_preferences(home, *reversed(paths))
    ports = verify_links(step, home, paths, network=network)
    last = paths[-1]
    step(f"""
const last = () => app.layout({ui.js(ui.card(last))}).y
expect(last() > 600).toBe(true)
await app.scroll("id:http-serve-scroll", 1800)
await app.waitUntil(() => last() >= 76 && last() + 120 <= 600)
""" + ui.press(ui.control(last, "stop")) + ui.wait(ui.control(last, "start")) + ui.wait("text:None"))
    ui.closed(ports[-1])
    assert ui.fetch(ports[0], "/")[2] == b"site 0"
    step(ui.press(ui.control(last, "remove")) + ui.wait(ui.CONFIRM) +
         'await app.keyboard.press("escape")\n' + ui.wait(ui.CONFIRM, gone=True) +
         ui.wait(ui.control(last, "start")))
    for path in reversed(paths):
        step('await app.scroll("id:http-serve-scroll", 1800)\nawait app.wait(180)\n')
        ui.removal(step, path, confirm=True)
    step(ui.wait(ui.EMPTY) + ui.wait("id:http-serve-scroll", gone=True) + ui.geometry(800, 600, empty=True))
    ui.closed(*ports)
    ui.check_preferences(home)
    assert ordinary.read_bytes() == b"unchanged"
    print("OVERFLOW PASS last row stopped, cancel retained, all removed, empty well restored", flush=True)


def failed_start(step, home, path):
    step(ui.viewport(960, 600) + ui.drop(path) + ui.wait(ui.control(path, "stop")))
    url, = ui.report(step)
    port = urlsplit(url).port
    start, stop = (ui.control(path, op) for op in ("start", "stop"))
    step(ui.press(stop) + ui.wait(start))
    ui.closed(port)
    moved = path.with_name("displaced")
    path.rename(moved)
    error = ui.press(start) + ui.contains("Http Serve cannot open") + """
await app.wait(350)
const toast = app.layout("id:notice-error")
expect(app.count("id:notice-error")).toBe(1)
expect(app.count("id:message-error")).toBe(0)
expect(Math.abs(toast.y-16)<1).toBe(true)
expect(Math.abs(toast.x+toast.width/2-480)<1.5).toBe(true)
expect(app.accessibility("id:notice-error").label).toContain("Operation failed")
""" + ui.NO_URLS + no_service_footer("Stopped")
    step(error + ui.press("id:notice-close") + ui.wait("id:notice-error", gone=True) +
         ui.wait(start) + ui.wait(ui.CONFIRM, gone=True))
    step(error + ui.wait("id:notice-error", gone=True) + "await app.wait(600)\n" + ui.wait(start) + ui.NO_URLS)
    ui.check_preferences(home, path)
    moved.rename(path)
    step(ui.press(start) + ui.wait(stop) + ui.wait("id:notice-error", gone=True))
    url, = ui.report(step)
    port = urlsplit(url).port
    assert ui.fetch(port, "/")[2] == b"site 0"
    print("ERROR PASS centered sole error at y=16, manual and timer dismissal, retry", port, flush=True)
    return port


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--only", choices=["overflow", "failure"])
    parser.add_argument("--loopback-only", action="store_true", help="Skip network access if incoming LAN requests are blocked")
    args = parser.parse_args()
    with TemporaryDirectory(prefix="http-delta-", dir="/tmp") as tmp:
        base = Path(tmp).resolve()
        home = base / "data"
        ui.configure(home, "en", "light")
        env = application_environment(base, base / "fnm", base / "nvm")
        paths = [base / f"共享 {i}" for i in range(6)]
        for i, path in enumerate(paths):
            path.mkdir()
            (path / "index.html").write_text(f"site {i}")
        ordinary = base / "file.txt"
        ordinary.write_bytes(b"unchanged")
        with live_window("App.tsx", home, env=env, startup_timeout=1800,
                         reject_log=("rebuilt App.tsx",)) as step:
            step(ui.ENTER + ui.wait(ui.EMPTY))
            if args.only != "failure":
                overflow(step, home, paths, ordinary, network=not args.loopback_only)
            if args.only != "overflow":
                port = failed_start(step, home, paths[0])
            ui.exit_app(step, "Confirm")
        if args.only != "overflow":
            ui.closed(port)
        assert all((p / "index.html").read_text() == f"site {i}" for i, p in enumerate(paths))
        print("PASS shutdown and all original bytes")


if __name__ == "__main__":
    main()
