"""Click Temporal Web UI twice with a busy port in an isolated production window."""
import argparse
import json
from pathlib import Path
import re
import shutil
import socket
import subprocess
from tempfile import TemporaryDirectory

from governance_window import SIZES, checked_owner, key, live_fixture, press, stopped, wait
from migration_probes import top_error
from native_window import live_window
from panel_button import panel_button


def red_pixels(path):
    # NSH tags the screenshot with the monitor profile. Sample the 32 pt slot
    # in the 1200 pt English window and ignore the message above it.
    rgb = subprocess.check_output([
        "magick", path, "-profile", "/System/Library/ColorSync/Profiles/sRGB Profile.icc",
        "-crop", "64x64+826+184", "-depth", "8", "rgb:-",
    ])
    assert len(rgb) == 64 * 64 * 3
    return sum(abs(r-245) <= 5 and abs(g-108) <= 5 and abs(b-108) <= 5
               for r, g, b in zip(*[iter(rgb)] * 3))


def check(base, releases, shots):
    home, run, env, bins, ports = live_fixture(base, "temporal", SIZES[0], releases)
    root = run / "server/temporal"
    shutil.copytree(releases / "temporal-ui", run / "app/temporal-ui")
    config = (root / "config/temporal-ui.yaml").read_text()
    port = int(re.search(r"(?m)^port: (\d+)$", config)[1])
    start = "service-start-" + key(bins[0])
    stop = "service-stop-" + key(bins[0])
    button = "temporal-web"

    def shot(path):
        return ('await app.hover("id:nav-temporal")\nawait app.wait(350)\n'
                + panel_button(button)
                + 'expect(app.layout("id:temporal-web").x).toBe(413)\n'
                + 'expect(app.layout("id:temporal-web").y).toBe(92)\n'
                + 'expect(app.enabled("id:temporal-web")).toBe(true)\n'
                + f'await app.screenshot({json.dumps(str(path))})\n')

    with socket.socket() as holder:
        holder.bind(("127.0.0.1", port))
        holder.listen()
        with live_window("App.tsx", home, env=env, private_profile=True, startup_timeout=1800) as step:
            idle = shots / "temporal-panel-idle.png"
            step(press("nav-temporal") + press("tab-service") + wait(start)
                 + f'await app.waitUntil(()=>app.enabled("id:{start}"))\n'
                 + press(start) + wait(stop, 60000)
                 + f'await app.waitUntil(()=>app.enabled("id:{stop}"))\n' + shot(idle))
            pid = checked_owner(run, "temporal", bins[0], ports)
            assert red_pixels(idle) == 0
            for attempt in (1, 2):
                png = shots / f"temporal-panel-error-{attempt}.png"
                step(press(button) + top_error(f"Temporal UI port {port}", window_width=1200)
                     + shot(png) + press("message-close")
                     + 'await app.waitUntil(()=>!app.count("id:message-error"))\n')
                count = red_pixels(png)
                assert count > 35, count
                assert checked_owner(run, "temporal", bins[0], ports) == pid
                assert not (root / "temporal-ui.pid").exists()
                with socket.create_connection(holder.getsockname(), timeout=2) as probe:
                    holder.settimeout(2)
                    client, remote = holder.accept()
                    with client:
                        assert remote == probe.getsockname()
                print("Temporal", pid, "Web UI port", port, "failure", attempt, "red pixels", count, flush=True)
            step(press(stop) + wait(start, 60000)
                 + 'await app.waitUntil(()=>!app.count("id:temporal-web"))\n')
            stopped(run, "temporal", pid, ports)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--releases", type=Path, required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    dest = args.screenshots_dir.resolve()
    dest.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-profile-") as temp:
        check(Path(temp).resolve(), args.releases.resolve(strict=True), dest)
