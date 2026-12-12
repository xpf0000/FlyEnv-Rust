"""Verify the regular macOS etcd sources, cached official ZIP and managed deletion."""
import argparse
import hashlib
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
parser.add_argument("--archive", type=Path, required=True, help="An official etcd-<version>.zip cache entry")
parser.add_argument("--other-bin", type=Path, help="Copy another real etcd server to check selection after removal")
parser.add_argument("--screenshots-dir", type=Path)
args = parser.parse_args()
archive = args.archive.resolve(strict=True)
version = archive.stem.removeprefix("etcd-")
assert archive.name == f"etcd-{version}.zip" and all(x.isdigit() for x in version.split("."))
package = "package-" + version


def click(name):
    return f'await app.waitFor("id:{name}")\nawait app.press("id:{name}")\n'


def action(verb):
    return (f'await app.waitUntil(()=>app.count("id:{package}")>0 && app.enabled("id:{package}") && '
            f'app.accessibility("id:{package}")?.label==="{verb} etcd-{version}",{{timeout:80000}})\n')


def shot(name):
    if not args.screenshots_dir:
        return ""
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    file = (args.screenshots_dir / f"etcd-versions-{name}.png").resolve()
    return f'await app.screenshot({json.dumps(str(file))})\n'


with tempfile.TemporaryDirectory(prefix="flyenv-etcd-static-window-", dir="/tmp") as tmp:
    base = Path(tmp).resolve()
    home = base / "app"
    home.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update(etcd=True, node=False)
    visibility.write_text(json.dumps(settings))
    env = application_environment(base, base / "fnm", base / "nvm")
    root = home / "etcd"
    destination = root / "packages" / f"etcd-{version}"
    binary = destination / "etcd"
    select = "select-poc-" + version
    cached = root / "cache" / archive.name
    enter = click("nav-etcd") + click("tab-versions")
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        steps(enter + action("Install") + 'expect(app.count("id:tab-port")).toBe(0)\n'
              + 'expect(app.accessibility("id:tab-static").selected).toBe(true)\n' + shot("catalog"))
        shutil.copy2(archive, cached)
        document = root / "etcd.yaml"
        with socket.socket() as client, socket.socket() as peer:
            client.bind(("127.0.0.1", 0))
            peer.bind(("127.0.0.1", 0))
            api_port, peer_port = client.getsockname()[1], peer.getsockname()[1]
        document.write_text(document.read_text().replace("2379", str(api_port)).replace("2380", str(peer_port)))
        config = document.read_bytes()
        steps(click(package) + action("Uninstall") + shot("installed"))
        for name in ("etcd", "etcdctl", "etcdutl"):
            assert (destination / name).is_file() and not (destination / name).is_symlink()
        assert f"etcd Version: {version}" in subprocess.check_output([binary, "--version"], text=True)
        steps(click("tab-service") + click(select) + click("tab-versions") + action("Uninstall")
              + click(package) + 'await app.waitFor("id:version-delete-force")\n' + shot("manual") + click("version-delete-force")
              + 'await app.paste("id:version-delete-input",{text:"force delete"})\n'
              + 'expect(app.enabled("id:version-delete-confirm")).toBe(false)\n'
              + 'expect(app.texts().some(t=>t.includes("It does not just remove a link"))).toBe(true)\n'
              + shot("wrong-phrase") + 'await app.keyboard.press("enter")\n'
              + click("version-delete-back") + click("version-delete-force")
              + 'expect(app.value("id:version-delete-input")).toBe("")\n'
              + 'await app.paste("id:version-delete-input",{text:"Force Delete "})\n'
              + 'expect(app.enabled("id:version-delete-confirm")).toBe(false)\n'
              + click("version-delete-back") + click("version-delete-force")
              + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
              + 'expect(app.enabled("id:version-delete-confirm")).toBe(true)\n'
              + click("version-delete-back") + click("version-delete-force")
              + 'expect(app.value("id:version-delete-input")).toBe("")\n'
              + click("version-delete-back") + click("version-delete-cancel"))
        assert binary.is_file()
        steps(click("tab-brew") + 'expect(app.count("id:tab-port")).toBe(0)\n'
              + click("tab-service") + click("tab-versions")
              + 'expect(app.accessibility("id:tab-brew").selected).toBe(true)\n')
    preferences = root / "preferences.json"
    profile = json.loads(preferences.read_text())
    assert profile["selected"] == str(binary), profile
    other = str(base / "outside" / "etcd")
    if args.other_bin:
        original = args.other_bin.resolve(strict=True)
        banner = subprocess.check_output([original, "--version"], text=True, env={"HOME": str(base)})
        release = next(line.split(": ")[1] for line in banner.splitlines() if line.startswith("etcd Version: "))
        assert release != version and all(x.isdigit() for x in release.split("."))
        sibling = base / "legacy" / "app" / "etcd" / release / "etcd"
        sibling.parent.mkdir(parents=True)
        shutil.copy2(original, sibling)
        other = str(sibling)
        selected = (f'await app.waitUntil(()=>app.accessibility("id:select-{quote(other, safe="")}")?.selected===true,'
                    '{timeout:20000})\n')
    profile["notes"] = {str(binary): "Release test", other: "Unrelated version"}
    preferences.write_text(json.dumps(profile))
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
        steps(enter + action("Uninstall") + click("tab-service") + click("service-start-poc-" + version)
              + f'await app.waitFor("id:service-stop-poc-{version}",{{timeout:20000}})\n')
        ctl = [destination / "etcdctl", f"--endpoints=http://127.0.0.1:{api_port}", "--command-timeout=4s"]
        assert subprocess.check_output([*ctl, "put", "/delete", "retain"], text=True).strip() == "OK"
        steps(click("tab-versions") + action("Uninstall") + click(package)
              + 'await app.waitUntil(()=>app.texts().some(t=>t.includes("Release test")))\n'
              + click("version-delete-force")
              + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
              + 'expect(app.enabled("id:version-delete-confirm")).toBe(true)\n'
              + shot("confirmed") + click("version-delete-confirm") + action("Install"))
        assert not destination.exists()
        assert (root / "profiles" / version / "data/member/snap/db").is_file()
        for port in [api_port, peer_port]:
            with socket.socket() as probe:
                assert probe.connect_ex(("127.0.0.1", port)) != 0
        assert hashlib.sha256(cached.read_bytes()).digest() == hashlib.sha256(archive.read_bytes()).digest()
        assert (root / "etcd.yaml").read_bytes() == config
        prefs = json.loads((root / "preferences.json").read_text())
        assert prefs["selected"] == (other if args.other_bin else "") and prefs["notes"] == {other: "Unrelated version"}, prefs
        if args.other_bin:
            steps(click("tab-service") + selected)
    if args.other_bin:
        # Reopen on the surviving version. Reinstalling the package makes it a
        # non-current removal target, even when it sorts ahead of the selection.
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
            steps(click("nav-etcd") + selected + click("tab-versions") + action("Install")
                  + click(package) + action("Uninstall") + click("tab-service") + selected)
        assert binary.is_file()
        assert json.loads(preferences.read_text()) == prefs
        preferences.write_text(json.dumps({**prefs, "notes": {**prefs["notes"], str(binary): "Non-current"}}))
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
            steps(click("nav-etcd") + selected + click("tab-versions") + action("Uninstall") + click(package)
                  + 'await app.waitUntil(()=>app.texts().some(t=>t.includes("Non-current")))\n'
                  + click("version-delete-force")
                  + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
                  + click("version-delete-confirm") + action("Install") + click("tab-service") + selected)
        assert not destination.exists() and sibling.is_file()
        assert json.loads(preferences.read_text()) == prefs
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
            steps(click("nav-etcd") + selected)
        print("Etcd", release, "retained as the selected server after both removals and reopen")
    print("Etcd", version, "verified ZIP, scanned tools, two sources, cancellation, reopen, removal and cache retention")
