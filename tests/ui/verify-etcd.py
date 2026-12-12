"""Run the normal macOS etcd page with two real releases in a private legacy app tree."""
import argparse
import json
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--bins", nargs=2, type=Path, required=True)
parser.add_argument("--screenshots-dir", type=Path)
args = parser.parse_args()


def shot(name):
    if not args.screenshots_dir:
        return ""
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    path = args.screenshots_dir.resolve() / f"etcd-{name}.png"
    return f'\nawait app.screenshot({json.dumps(str(path))})\n'


def tab(name):
    return f'await app.press("id:tab-{name}")\n'


def row(action, binary):
    return f'id:{action}-{quote(str(binary), safe="")}'


def press(selector):
    target = json.dumps(selector)
    return f'await app.waitFor({target})\nawait app.press({target})\n'


with tempfile.TemporaryDirectory(prefix="flyenv-etcd-window-") as temp:
    root = Path(temp).resolve()
    home = root / "app"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update(etcd=True, node=False)
    visibility.write_text(json.dumps(settings))
    env = application_environment(root, root / "fnm", root / "nvm")
    releases = []
    for original in args.bins:
        original = original.resolve(strict=True)
        banner = subprocess.check_output([str(original), "--version"], text=True, env={"HOME": str(root)})
        version = next(line.removeprefix("etcd Version: ") for line in banner.splitlines() if line.startswith("etcd Version: "))
        directory = root / "legacy" / "app" / "etcd" / version
        directory.mkdir(parents=True)
        binary = directory / "etcd"
        shutil.copy2(original, binary)
        releases.append((version, binary, original.with_name("etcdctl")))
    with socket.socket() as client, socket.socket() as peer:
        client.bind(("127.0.0.1", 0))
        peer.bind(("127.0.0.1", 0))
        api_port, peer_port = client.getsockname()[1], peer.getsockname()[1]

    def ctl(client, *arguments):
        return subprocess.check_output([client, f"--endpoints=http://127.0.0.1:{api_port}",
                                        "--command-timeout=4s", *arguments], env={"HOME": str(root)}, text=True).strip()

    enter = press("id:nav-etcd") + 'await app.waitFor("id:etcd-tabs")\n'
    with live_window("App.tsx", home, env=env, startup_timeout=1800) as steps:
        steps(enter + 'await app.waitFor("text:Manage installed versions")\n' +
              press("text:Manage installed versions"))
        for i, (version, binary, client) in enumerate(releases):
            choose, start, stop = (row(action, binary) for action in ("select", "service-start", "service-stop"))
            steps(press(choose) + f'await app.waitUntil(()=>app.accessibility({json.dumps(choose)})?.selected===true)')
            if i == 0:
                steps(tab("config") + 'await app.waitFor("id:etcd-config-editor")')
                config = home / "etcd" / "etcd.yaml"
                text = config.read_text().replace("2379", str(api_port)).replace("2380", str(peer_port)) + "# window proof\n"
                steps('await app.paste("id:etcd-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n' +
                      f'await app.paste("id:etcd-config-editor",{{text:{json.dumps(text)}}})\n' +
                      'await app.keyboard.press("mod+s")\nawait app.waitUntil(()=>app.texts().some(s=>s.startsWith("Saved")))\n' +
                      press("id:notice-close") + tab("service"))
                assert config.read_text() == text
            steps(press(start) + f'await app.waitFor({json.dumps(stop)},{{timeout:20000}})\n' + (shot("service") if i == 0 else ""))
            if i == 0 and args.screenshots_dir:
                # The reference renderer loads the running row. Match that state on every tab.
                steps(tab("config") + 'await app.waitFor("id:etcd-config-editor")\n' +
                      shot("config") + tab("service") + f'await app.waitFor({json.dumps(stop)})')
            assert ctl(client, "get", "/native", "--print-value-only") == ""
            assert ctl(client, "put", "/native", version) == "OK"
            status = json.loads(ctl(client, "endpoint", "status", "-w", "json"))[0]["Status"]
            assert status["leader"] and status["version"] == version
            out_path = home / "etcd" / f"etcd-{version}-start-out.log"
            err_path = home / "etcd" / f"etcd-{version}-start-error.log"
            records = [json.loads(line) for line in out_path.read_text().splitlines() if line.startswith("{")]
            marker = next(row["msg"] for row in records if row.get("msg") == "starting an etcd server")
            assert err_path.read_bytes() == b""
            if i == 0 and args.screenshots_dir:
                fixtures = args.screenshots_dir / "fixtures"
                fixtures.mkdir(parents=True, exist_ok=True)
                rows = [{"bin": str(exe), "path": str(exe.parent), "version": release, "typeFlag": "etcd",
                         "enable": True, "run": exe == binary, "running": False, "inPath": False}
                        for release, exe, _ in reversed(releases)]
                (fixtures / "etcd-profiles.json").write_text(json.dumps({"module": "etcd", "rows": rows, "path": []}))
                for name in ["etcd.yaml", "etcd.yaml.default", f"etcd-{version}-start-out.log", f"etcd-{version}-start-error.log"]:
                    shutil.copy2(home / "etcd" / name, fixtures / name)
            steps(tab("out") + 'await app.waitFor("id:etcd-out-log")\n' +
                  f'await app.waitUntil(()=>app.texts().join("").includes({json.dumps(marker)}), {{timeout:10000}})\n' +
                  (shot("stdout") if i == 0 else "") + tab("error") + 'await app.waitFor("id:etcd-error-log")\n' +
                  f'await app.waitUntil(()=>app.enabled("id:log-clear") && app.enabled("id:log-reveal") && !app.texts().includes("No Logs") && !app.texts().join("").includes({json.dumps(marker)}))\n' +
                  (shot("stderr") if i == 0 else "") + tab("service") + press(stop) +
                  f'await app.waitFor({json.dumps(start)})')
            print("first window", version, "leader", status["leader"], "put OK", flush=True)
    with live_window("App.tsx", home, env=env, startup_timeout=1800) as steps:
        steps(enter)
        for version, binary, client in reversed(releases):
            choose, start, stop = (row(action, binary) for action in ("select", "service-start", "service-stop"))
            if binary == releases[-1][1]:
                steps(f'await app.waitUntil(()=>app.accessibility({json.dumps(choose)})?.selected===true)')
            else:
                steps(press(choose))
            steps(press(start) + f'await app.waitFor({json.dumps(stop)},{{timeout:20000}})')
            assert ctl(client, "get", "/native", "--print-value-only") == version
            if binary == releases[0][1]:
                # The existing button still refers to the old installation. Its strict stop
                # must fail even before the table learns about the replacement.
                binary.rename(binary.with_name("previous-etcd"))
                shutil.copy2(releases[1][1], binary)
                steps(press(stop) +
                      'await app.waitUntil(()=>app.texts().join("").includes("installation changed"))\n' +
                      press("id:notice-close"))
                assert ctl(client, "get", "/native", "--print-value-only") == version
                steps(press("id:service-refresh") +
                      f'await app.waitUntil(()=>app.texts().join("").includes("running etcd {version} member no longer matches"))\n' +
                      f'await app.waitFor({json.dumps(start)})\n' +
                      shot("replaced-owner") + press("text:Stop"))
                print("replaced row refused to stop the prior owner; separate owner Stop used", flush=True)
            else:
                steps(press(stop) + f'await app.waitFor({json.dumps(start)})')
            print("second window", version, "KV retained", flush=True)
    for port in (api_port, peer_port):
        with socket.socket() as conn:
            assert conn.connect_ex(("127.0.0.1", port)) != 0
    print("Normal macOS window, both releases, both journals, isolated KV and ports verified")
