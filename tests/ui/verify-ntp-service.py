"""macOS only. Download the official binary in a private home, run UDP exclusively on loopback."""
import argparse
import json
import os
import platform
import runpy
import socket
import struct
import subprocess
import tempfile
import time
from pathlib import Path

from native_window import live_window

helpers = runpy.run_path(str(Path(__file__).with_name("verify-ntp-plugin.py")))
profile, press, wait, absent, displayed = (helpers[k] for k in ("profile", "press", "wait", "absent", "displayed"))
LOOP = "127.0.0.1"
PACKAGE = "package-0.0.3"


def query(port):
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as client:
        client.settimeout(2)
        client.connect((LOOP, port))
        request = bytearray(48)
        request[0] = 0x23
        struct.pack_into("!I", request, 40, int(time.time()) + 2208988800)
        client.send(request)
        response = client.recv(512)
        assert len(response) >= 48 and response[0] & 7 == 4
        assert request[40:] == response[24:32]
        assert struct.unpack_from("!I", response, 40)[0] - 2208988800 == 1893456000


def run(base, language, output, pinned):
    zh = language == "zh"
    width, theme = (900, "dark") if zh else (1200, "light")
    home, env = profile(base, "zh-CN" if zh else "en", theme, online=True)
    directory = home / "ntp-server"
    arch = {"arm64": "arm64", "x86_64": "amd64"}[platform.machine()]
    binary = directory / "packages/0.0.3" / f"ntp-server-darwin-{arch}"
    suffix = "poc-0.0.3"
    start, stop = "service-start-" + suffix, "service-stop-" + suffix
    config = directory / "config.json"
    states = []
    if pinned:
        assert arch == "arm64"
        subprocess.run(["cargo", "test", "--offline", "--locked", "-p", "flyenv-ntp-server", "--lib", "--",
                        "--ignored", "--exact", "releases::github::prepare_window_installation", "--nocapture"],
                       env=dict(os.environ, FLYENV_TEST_NTP_BASE=str(base)), check=True)
        assert binary.is_file()

    def shot(key):
        target = base / f"{language}-{width}-{theme}-ntp-plugin-{key}.png"
        states.append(target)
        return ('await app.hover("id:tab-service")\nawait app.wait(460)\n'
                + f"await app.screenshot({json.dumps(str(target))})\n")

    def action(label):
        return (f'await app.waitUntil(()=>app.count("id:{PACKAGE}")>0 && app.enabled("id:{PACKAGE}") && '
                + f'app.accessibility("id:{PACKAGE}")?.label?.startsWith("{label} "),{{timeout:75000}})\n')

    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        enter = f"await app.setViewport({width},800)\n" + press("nav-ntp-server") + wait("ntp-tabs")
        if pinned:
            step(enter + wait(start) + press("tab-versions") + wait("tab-static"))
        else:
            step(enter + wait("tab-static") + action("安装" if zh else "Install")
                 + absent("tab-brew") + absent("tab-port"))
            step(press(PACKAGE))
        step(action("卸载" if zh else "Uninstall") + shot("version-static"))
        assert binary.is_file() and not config.exists()
        with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as reservation:
            reservation.bind((LOOP, 0))
            port = reservation.getsockname()[1]
            settings = {"clock": {"mode": "frozen", "frozenTime": "2030-01-01T00:00:00.000Z"},
                        "ntp": {"listenAddress": f"{LOOP}:{port}", "logRequests": True},
                        "upstream": {"enabled": False, "servers": []}, "api": {"enabled": False}}
            saved = json.dumps(settings)
            config.write_text(saved)
            config.chmod(0o600)
            step(press("tab-service") + wait(start) + absent("ntp-usage") + shot("service-stopped"))
        step(press(start) + wait(stop) + wait("ntp-usage") + shot("service-running"))
        query(port)
        # Usage reads the saved document. Never restart with a wildcard listener.
        try:
            for key, host, expected in [("ipv4", "0.0.0.0", LOOP), ("ipv6", "[::]", "::1")]:
                settings["ntp"]["listenAddress"] = f"{host}:{port}"
                config.write_text(json.dumps(settings))
                step(press("ntp-usage") + wait("ntp-usage-address") + displayed(expected)
                     + displayed(str(port)) + shot("usage-" + key) + press("ntp-usage-close"))
            config.write_text("{")
            step(press("ntp-usage") + wait("ntp-usage-unavailable")
                 + shot("usage-unavailable") + press("ntp-usage-close"))
        finally:
            config.write_text(saved)
        query(port)
        step(press(stop) + wait(start) + absent("ntp-usage"))
        with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as check:
            check.bind((LOOP, port))
        step(press("tab-versions") + action("卸载" if zh else "Uninstall")
             + press(PACKAGE) + press("version-delete-force") + wait("version-delete-input")
             + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
             + press("version-delete-confirm") + action("安装" if zh else "Install"))
        assert not binary.parent.exists() and config.read_text() == saved
    if output:
        output.mkdir(parents=True, exist_ok=True)
        for path in states:
            subprocess.run(["/usr/bin/sips", "--resampleWidth", str(width), path,
                            "--out", output / path.name], check=True, stdout=subprocess.DEVNULL)
    print(language, "official installation, supervised UDP, usage and safe removal passed", flush=True)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--pinned", action="store_true", help="Preinstall from the verified arm64 digest")
    cli.add_argument("--language", choices=("en", "zh"))
    cli.add_argument("--screenshots-dir", type=Path)
    args = cli.parse_args()
    for lang in [args.language] if args.language else ["en", "zh"]:
        with tempfile.TemporaryDirectory(prefix="flyenv-ntp-live-") as tmp:
            run(Path(tmp).resolve(), lang, args.screenshots_dir, args.pinned)
