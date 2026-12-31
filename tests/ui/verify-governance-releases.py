"""Full macOS arm64 archives through the five production desktop Version pages."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import time
from urllib.parse import quote

from governance_window import PROFILES, catalog as seed, profile, press, use_desktop_json, wait
from native_window import live_window
from search_window import verify_system_copy

# Cache names are independent of publisher filenames.
ASSETS = {
    "consul": ("2.1.1", "zip", "https://releases.hashicorp.com/consul/{v}/consul_{v}_darwin_arm64.zip",
               "consul-2.json", "bootstrap_expect"),
    "etcd": ("3.7.5", "zip", "https://github.com/etcd-io/etcd/releases/download/v{v}/etcd-v{v}-darwin-arm64.zip",
             "etcd.yaml", "etcd-flyenv-test"),
    "rnacos": ("0.8.10", "tgz",
               "https://github.com/nacos-group/r-nacos/releases/download/v{v}/rnacos-aarch64-apple-darwin-v{v}.tar.gz",
               "rnacos.env", "RNACOS_DATA_DIR"),
    "temporal": ("1.33.0", "tar.gz",
                 "https://github.com/temporalio/temporal/releases/download/v{v}/temporal_{v}_darwin_arm64.tar.gz",
                 "config/temporal-v{v}.yaml", "visibility.db"),
    "temporal-cli": ("1.11.0", "tar.gz",
                     "https://github.com/temporalio/cli/releases/download/v{v}/temporal_cli_{v}_darwin_arm64.tar.gz",
                     "temporal-cli-v{v}.conf", "headless=false"),
}


def checksum(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def initial_selection(step, module, home, run, install, executable, version, shot):
    # Consult both sides of the desktop binding before any explicit selection,
    # start, refresh or write through the editor.
    data = json.loads((home / "user.json").read_text())
    assert data["setup"]["untouched"] == 17
    current = data["server"][module]["current"]
    assert (current["bin"], current["version"]) == (str(executable), version)
    row = quote(str(executable), safe="")
    step(f'await app.waitUntil(()=>app.accessibility("id:select-{row}")?.selected===true)\n'
         + 'expect(app.count("id:message-error")+app.count("id:notice-error")).toBe(0)\n')
    required = [executable.name]
    if module == "etcd":
        required.extend(["etcdctl", "etcdutl"])
    assert all((install / name).is_file() and (install / name).stat().st_size for name in required)
    file = run / "server" / module / ASSETS[module][3].format(v=version)
    marker = ASSETS[module][4]
    tab, editor = "config", module + "-config-editor"
    step(press("tab-" + tab) + wait(editor)
         + f'await app.waitUntil(()=>app.value("id:{editor}").includes({json.dumps(marker)}))\n'
         + 'expect(app.count("id:message-error")+app.count("id:notice-error")).toBe(0)\n'
         + shot("first-config") + press("tab-service") + wait("service-start-" + row))
    assert marker in file.read_text()
    print(module, "first selection", executable.relative_to(run), "members", required,
          "configuration", file.relative_to(run), marker, flush=True)


def verify(module, base, shots, packages, damaged_cache=False, save=None):
    home, run, env = profile(base, module)
    use_desktop_json(home)
    version, extension, template, config, _ = ASSETS[module]
    url = template.format(v=version)
    package = f"{module}-{version}.{extension}"
    cache = run / "server/cache" / package
    cache.parent.mkdir(parents=True)
    if packages is not None:
        subprocess.run(["/bin/cp", "-c", packages / package, cache], check=True)
        # Exercise extraction metadata with a private test attribute on the
        # disposable cache copy. Leave the original and OS attributes alone.
        marker = "org.flyenv.test.cache"
        subprocess.run(["/usr/bin/xattr", "-w", marker, "cache-only", cache], check=True)
    if damaged_cache:
        cache.write_bytes(b"not an archive")
        cache.chmod(0o600)
    seed(home, module, [version])
    catalog = home / module / "cache/versions-mac-arm64.json"
    protected = run / "server" / module / "keep.txt"
    protected.parent.mkdir(parents=True)
    protected.write_text("keep this file")
    install = run / "app" / module / version
    executable = install / PROFILES[module][1]
    button = "package-" + version
    row = quote(str(executable), safe="")
    assert not install.exists() and not (protected.parent / config.format(v=version)).exists()
    selector = json.dumps("id:" + button)
    label = f'app.accessibility({selector})?.label ?? ""'

    def shot(name):
        return 'await app.screenshot(' + json.dumps(str(shots / (module + "-" + name + ".png"))) + ')\n'

    def state(action):
        return (f'await app.waitUntil(()=>({label}).startsWith("{action} ") && app.enabled({selector}),'
                '{timeout:16000})\n')

    print(module, "cached" if packages else "damaged cache" if damaged_cache else "online", version, flush=True)
    with live_window("App.tsx", home, env=env, startup_timeout=1800, private_profile=True) as step:
        step(press("nav-" + module) + wait("tab-static") + wait(button) + state("Install"))
        verify_system_copy(step, press("copy-" + button) + wait("message-success"), url)
        step(press("message-close") + press(button) + 'await app.wait(100)\n' + shot("started"))
        step(press("tab-service") + wait("service-controls-heading") + press("tab-versions") + wait(button)
             + shot("returned"))
        # NSH caps each attached batch. Keep observing the same transfer, even
        # when a large release takes several minutes over a slow connection.
        until = time.monotonic() + 360
        while time.monotonic() < until:
            step(f'const ready = () => ({label}).startsWith("Uninstall ")\n'
                 'try { await app.waitUntil(()=>ready() || app.shows("id:message-error"), {timeout:10000}) } catch {}\n'
                 'if (app.shows("id:message-error")) throw new Error(app.texts().join(" | "))\n')
            if executable.is_file():
                break
        assert executable.is_file(), f"{module} {version} was not published before the UI test deadline"
        step(state("Uninstall") + shot("installed") + press("tab-service") + wait("service-version-" + row)
             + wait("service-start-" + row) + shot("scanned"))
        initial_selection(step, module, home, run, install, executable, version, shot)
        receipt = json.loads((install / ".flyenv-install.json").read_text())
        assert receipt["url"] == url
        assert receipt["executable"]["size"] == executable.stat().st_size
        if packages is not None:
            assert checksum(cache) == checksum(packages / package)
        if damaged_cache:
            assert cache.stat().st_size > 1024 * 1024 and not list(install.parent.glob(".transfer-*"))
            print(module, "replaced invalid cache", cache.name, checksum(cache), flush=True)
        if save is not None:
            target = save / package
            if target.exists() or target.is_symlink():
                raise FileExistsError(target)
            subprocess.run(["/bin/cp", "-nc", cache, target], check=True)
            assert checksum(cache) == checksum(target)
        inode = executable.stat().st_ino
        if packages is not None:
            assert subprocess.check_output(["/usr/bin/xattr", "-p", marker, cache]).strip() == b"cache-only"
            assert marker not in subprocess.check_output(["/usr/bin/xattr", executable], text=True).splitlines()
            assert os.access(executable, os.X_OK)
            print(module, "cache xattr retained only on archive", oct(executable.stat().st_mode & 0o777), flush=True)
            # Move only our isolated installation. A second feed read would
            # replace the current table with this sentinel version instead.
            previous = catalog.read_bytes()
            sentinel = json.dumps(["0.0.1"]).encode()
            catalog.write_bytes(sentinel)
            parked = base / "outside-catalog"
            refresh = press("service-refresh") + 'await app.waitUntil(()=>app.enabled("id:service-refresh"),{timeout:20000})\n'
            try:
                install.rename(parked)
                step(refresh + f'await app.waitUntil(()=>!app.count("id:service-version-{row}"))\n'
                     + press("tab-versions") + state("Install") + shot("moved"))
                parked.rename(install)
                step(press("tab-service") + refresh + wait("service-version-" + row))
                step(press("tab-versions") + state("Uninstall") + shot("restored") + press("tab-service"))
                assert catalog.read_bytes() == sentinel and executable.stat().st_ino == inode
                print(module, "cached Static table reconciled after external move and restoration", flush=True)
            finally:
                catalog.write_bytes(previous)
        step(press("tab-versions") + press(button) + wait("version-delete-reveal") + shot("removal")
             + press("version-delete-cancel") + state("Uninstall"))
        assert executable.stat().st_ino == inode
        step(press(button) + press("version-delete-force") + wait("version-delete-input")
             + 'await app.paste("id:version-delete-input",{text:"force delete"})\n'
             + 'expect(app.enabled("id:version-delete-confirm")).toBe(false)\n'
             + shot("mismatch") + press("version-delete-back"))
        assert executable.stat().st_ino == inode
        step('if(app.shows("id:version-delete-cancel"))await app.press("id:version-delete-cancel")\n'
             + state("Uninstall") + press(button) + press("version-delete-force") + wait("version-delete-input")
             + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
             + 'await app.waitUntil(()=>app.enabled("id:version-delete-confirm"))\n'
             + shot("confirmed") + press("version-delete-confirm") + state("Install")
             + press("tab-service") + 'await app.waitFor("text:No Data")\n' + shot("removed"))
    assert not install.exists() and protected.read_text() == "keep this file"
    assert cache.exists()
    print(module, "verified", version, "URL, install, rescan, two cancellations, identity, removal and retained data",
          flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    source = parser.add_mutually_exclusive_group()
    source.add_argument("--archives", type=Path, help="Official macOS archives; omit to test direct downloads")
    source.add_argument("--damaged-cache", action="store_true", help="Replace a malformed cache entry over HTTPS")
    parser.add_argument("--keep-archives", type=Path, help="Copy the resulting archives to an empty directory for offline tests")
    parser.add_argument("--module", action="append", choices=PROFILES)
    args = parser.parse_args()
    shots = args.screenshots_dir.resolve()
    shots.mkdir(parents=True, exist_ok=True)
    if args.keep_archives:
        args.keep_archives.mkdir(parents=True, exist_ok=True)
    for flag in args.module or PROFILES:
        with TemporaryDirectory(prefix="flyenv-profile-") as temp:
            verify(flag, Path(temp).resolve(), shots, args.archives, args.damaged_cache, args.keep_archives)
