"""Exercise the ordinary Consul UI with a private copy, private loopback listeners and data."""
import argparse
from contextlib import ExitStack
import json
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment
from search_window import show_search_navigation


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--bin", type=Path, required=True)
parser.add_argument("--screenshots-dir", type=Path, required=True)
args = parser.parse_args()
shots = args.screenshots_dir.resolve()
shots.mkdir(parents=True, exist_ok=True)


def shot(name):
    return f'await app.screenshot({json.dumps(str(shots / ("consul-" + name + ".png")))})\n'


def wait(name):
    return f'await app.waitFor("id:{name}",{{timeout:40000}})\n'


def press(name):
    return wait(name) + f'await app.press("id:{name}")\n'


def reserve():
    with ExitStack() as owned:
        ports = {}
        for name in ["http", "server", "serf_lan", "serf_wan", "dns"]:
            stream = owned.enter_context(socket.socket())
            stream.bind(("127.0.0.1", 0))
            port = stream.getsockname()[1]
            if name in ["serf_lan", "serf_wan", "dns"]:
                datagram = owned.enter_context(socket.socket(type=socket.SOCK_DGRAM))
                datagram.bind(("127.0.0.1", port))
            ports[name] = port
        return ports


def http(path, *extra):
    return subprocess.check_output(["/usr/bin/curl", "-q", "--noproxy", "*", "-fsS", "--max-time", "5",
                                    *extra, f"http://127.0.0.1:{ports['http']}{path}"], text=True)


with tempfile.TemporaryDirectory(prefix="consul-window-", dir="/tmp") as tmp:
    base = Path(tmp).resolve()
    home = base / "app"
    home.mkdir()
    show_search_navigation(home, "consul")
    env = application_environment(base, base / "fnm", base / "nvm")
    banner = subprocess.check_output([args.bin, "version"], env={"HOME": str(base)}, text=True)
    version = banner.splitlines()[0].split("Consul v")[1].strip()
    major = version.split(".")[0]
    directory = base / "legacy/app/consul" / version
    directory.mkdir(parents=True)
    binary = directory / "consul"
    shutil.copy2(args.bin, binary)
    root = home / "consul"
    live = root / f"consul-{major}.json"
    default = root / f"consul-{major}.default"
    data = root / f"consul-{major}-data"
    log = root / "consul.log"
    suffix = quote(str(binary), safe="")
    select, start, stop = [op + "-" + suffix for op in ("select", "service-start", "service-stop")]
    ports = reserve()
    for reopen in [False, True]:
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
            steps(press("nav-consul") + press("tab-service") + wait(select)
                  + f'expect(app.enabled("id:{select}")).toBe(false)\n'
                  + 'expect(app.count("id:consul-web")).toBe(0)\n' + shot("stopped"))
            prefs = root / "preferences.json"
            assert json.loads(prefs.read_text())["selected"] == str(binary), prefs.read_text()
            if not reopen:
                steps(press("tab-config") + wait("consul-config-editor"))
                assert live.read_bytes() == default.read_bytes()
                config = json.loads(live.read_text())
                config.update(node_name="flyenv-consul-ui", ports=dict(ports, https=-1, grpc=-1, grpc_tls=-1), disable_update_check=True)
                doc = json.dumps(config, indent=2)
                steps('await app.paste("id:consul-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
                      + 'await app.paste("id:consul-config-editor",{text:' + json.dumps(doc) + '})\n'
                      + 'await app.keyboard.press("mod+s")\nawait app.waitFor("id:message-success")\n'
                      + press("message-close") + press("tab-service"))
                assert live.read_text() == doc
            steps(press(start) + wait(stop) + wait("consul-web")
                  + 'await app.waitUntil(()=>app.enabled("id:consul-choose"))\n'
                  + f'expect(app.accessibility("id:consul-data").label).toBe({json.dumps(str(data))})\n'
                  + shot("running"))
            pid = int((root / "consul.pid").read_text())
            assert "<title>Consul" in http("/ui/")
            assert json.loads(http("/v1/status/leader")) == "127.0.0.1:" + str(ports["server"])
            dns = subprocess.check_output(["/usr/bin/dig", "@127.0.0.1", "-p", str(ports["dns"]),
                                           "consul.service.consul", "A", "+short", "+time=2", "+tries=1"], text=True)
            assert dns.strip() == "127.0.0.1", dns
            if not reopen:
                assert http("/v1/kv/private/ui", "-X", "PUT", "--data", "retained") == "true"
            assert http("/v1/kv/private/ui?raw") == "retained"
            print("Consul", version, "PID", pid, ports, "reopen", reopen, flush=True)
            assert log.stat().st_size > 0
            prefs = root / "preferences.json"
            assert json.loads(prefs.read_text())["selected"] == str(binary), prefs.read_text()
            if not reopen:
                steps(press("tab-config") + wait("consul-config-editor") + shot("config")
                      + press("tab-logs") + wait("consul-log") + shot("logs") + press("tab-service"))
                fixtures = shots / "fixtures"
                fixtures.mkdir(exist_ok=True)
                for file in [live, default, log]:
                    shutil.copyfile(file, fixtures / file.name)
                row = {"version": version, "path": str(directory), "bin": str(binary), "enable": True}
                (fixtures / "consul-profiles.json").write_text(json.dumps({"rows":[row], "baseDir":str(home)}))
            if reopen:
                binary.rename(binary.with_name("previous-consul"))
                shutil.copy2(args.bin, binary)
                # A status poll may already have detached the row before NSH reattaches.
                steps(f'if (app.count("id:{stop}")) {{\n' + press(stop)
                      + 'await app.waitUntil(()=>app.accessibility("id:message-error")?.label.includes("executable changed"))\n'
                      + press("message-close") + '}\n' + wait(start))
                assert int((root / "consul.pid").read_text()) == pid
                assert http("/v1/kv/private/ui?raw") == "retained"
                steps(press("service-refresh") + wait(start)
                      + 'await app.waitUntil(()=>app.texts().join("").includes("member no longer matches"))\n'
                      + 'expect(app.count("id:consul-web")).toBe(0)\n'
                      + shot("replaced-owner") + 'await app.press("text:Stop")\n')
                print("Replaced program preserves the prior member until explicit owner Stop", flush=True)
            else:
                steps(press(stop))
            steps(wait(start) + 'await app.waitUntil(()=>app.count("id:consul-web")===0)\n'
                  + 'expect(app.count("id:consul-choose")).toBe(0)\n')
            assert not (root / "consul.pid").exists()
            for port in ports.values():
                with socket.socket() as probe:
                    assert probe.connect_ex(("127.0.0.1", port)) != 0
            assert live.read_text() == doc

            if reopen:
                # The shared log survives losing the selected installation and then the last one.
                other = directory.parent / "other" / "consul"
                other.parent.mkdir()
                binary.rename(other)
                binary.with_name("previous-consul").unlink()
                fallback = "select-" + quote(str(other), safe="")
                steps(press("service-refresh") + wait(fallback))
                assert json.loads((root / "preferences.json").read_text())["selected"] == str(other)
                other.unlink()
                steps(press("service-refresh")
                      + f'await app.waitUntil(()=>app.count("id:{fallback}")===0)\n'
                      + press("tab-logs") + wait("consul-log") + shot("uninstalled-log"))
                assert log.stat().st_size > 0
                print("External replacement fallback and shared log without installations passed", flush=True)
