"""Private macOS lifecycle experiments for the counter and migrated Command Shortcuts."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import shortcuts
import threading
import time
from http.server import BaseHTTPRequestHandler, HTTPServer

HERE = Path(__file__).resolve().parent


def run(*args, **kw):
    subprocess.run(args, check=True, timeout=180, **kw)


def digest(*files):
    h = hashlib.sha256()
    for path in files:
        h.update(hashlib.sha256(path.read_bytes()).digest())
    return h.hexdigest()


def build(root, version):
    folder = root / f"counter-{version}"
    shutil.copytree(HERE / "plugins/counter", folder)
    manifest = folder / "plugin.json"
    info = json.loads(manifest.read_text())
    page = folder / info["render"]
    worker = folder / info["fork"]
    if version == 2:
        page.write_text(page.read_text().replace("Start one", "Start two")
                        .replace("First ", "Second ").replace("value + 1", "value - 2"))
        worker.write_text(worker.read_text().replace("n * 2", "n * 3"))
        info["version"] = "2.0.0"
        manifest.write_text(json.dumps(info))
    run("nsh", "build", "entry.ts", "--release", "--split", cwd=folder)
    run("rustc", worker, "-o", folder / "worker", cwd=folder)
    package = folder / "dist"
    (package / "render").mkdir(parents=True)
    (package / "fork").mkdir()
    info.update(api=1, platform="darwin-arm64", render="render/index.js", fork="fork/counter.plugin")
    (package / "plugin.json").write_text(json.dumps(info))
    shutil.copy(folder / ".nsh/out/Page.js", package / info["render"])
    shutil.copy(folder / "worker", package / info["fork"])
    return pack(folder, version)


def pack(folder, version, plugin="counter"):
    package = folder / "dist"
    archive = folder / f"{plugin}-{version}.0.0.flyenv-plugin"
    run("/usr/bin/tar", "--format=7zip", "-cf", archive, "plugin.json", "render", "fork",
        cwd=package, env=dict(os.environ, COPYFILE_DISABLE="1", LC_ALL="C"))
    return archive.read_bytes()


def build_manager(root):
    repo = HERE.parents[2]
    (root / "src").mkdir()
    shutil.copy(HERE / "manager.rs", root / "src/main.rs")
    shutil.copy(repo / "crates/application/src/plugins/archive.rs", root / "src")
    shutil.copy(repo / "Cargo.lock", root)
    (root / "Cargo.toml").write_text((HERE / "Cargo.toml.in").read_text().replace("__REPO__", str(repo)))
    env = dict(os.environ, CARGO_TARGET_DIR=str(root / "target"), RUSTUP_TOOLCHAIN="stable")
    env["PATH"] = str(Path.home() / ".cargo/bin") + ":" + env["PATH"]
    run("cargo", "build", "--quiet", "--offline", cwd=root, env=env)
    shutil.copy(root / "target/debug/probe-manager", root / "manager")


def probe(root, plugin="counter"):
    build_manager(root)
    for name in ("App.tsx", "nsh.json"):
        template = (HERE / (name + ".in")).read_text()
        (root / name).write_text(template.replace("__ROOT__", str(root)).replace("__ID__", plugin))
    (root / "chunks").mkdir()
    (root / "profile").mkdir()
    if plugin == shortcuts.ID:
        shutil.copy(shortcuts.REPO / "src/theme/tokens.json", root)
        config = root / "nsh.json"
        config.write_text(json.dumps(dict(json.loads(config.read_text()), theme="tokens.json")))
        run("swiftc", HERE / "form.swift", "-o", root / "form", cwd=root)
    run("swiftc", HERE.parents[1] / "ui/packaged-application.swift", "-o", root / "ax", cwd=root)
    run("nsh", "package", "--target", "macos", "-o", "host", cwd=root)
    contents = root / "host/Probe.app/Contents"
    exe = contents / "MacOS/Probe"
    bundle = contents / "Resources/nsh/bundle.nshc"
    before = digest(exe, bundle, root / "manager")
    env = dict(os.environ, NSH_CHUNK_DIR=str(root / "chunks"))
    state = root / "plugins.json"
    installed = root / "plugins" / plugin
    packages, requests = {}, []
    control = "counter" if plugin == "counter" else "shortcuts-add-folder"

    class Registry(BaseHTTPRequestHandler):
        def do_GET(self):
            data = packages.get(self.path)
            if data is None:
                self.send_error(404)
                return
            requests.append(self.path)
            self.send_response(200)
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)

    def start():
        return subprocess.Popen([exe], cwd=root, env=env)

    def stop():
        app.terminate()
        try:
            app.wait(timeout=5)
        except subprocess.TimeoutExpired:
            app.kill()
            app.wait()

    def ax(action, name):
        for _ in range(30):
            test = subprocess.run([root / "ax", str(app.pid), "com.flyenv.probe", action, name],
                                  capture_output=True, timeout=20)
            if test.returncode != 2 or app.poll() is not None:
                break
            time.sleep(.1)
        if test.returncode:
            raise RuntimeError(action, name, test.stderr, app.poll())

    def press(name, label):
        ax("enabled", name)
        ax("press", name)
        ax("wait-label", label)
        print(app.pid, name, label)

    def check(version):
        record = json.loads(state.read_text())[plugin]
        assert record == {"enabled": True, "activeVersion": version, "hash": trust[version]}
        assert list(installed.iterdir()) == [installed / version]
        assert [f.name for f in (root / "chunks").iterdir()] == [trust[version] + ".js"]
        worker = installed / version / f"fork/{plugin}.plugin"
        run("codesign", "--verify", worker)
        signature = subprocess.check_output(["codesign", "-dv", worker], stderr=subprocess.STDOUT)
        assert b"Signature=adhoc" in signature
        print(version, "ad-hoc worker xattrs", subprocess.check_output(["/usr/bin/xattr", worker], text=True).splitlines())

    with HTTPServer(("127.0.0.1", 0), Registry) as server:
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        app = start()
        try:
            ax("wait-label", "Not installed")
            ax("absent", control)
            trust = {"port": server.server_port}
            for n in (1, 2):
                data = build(root, n) if plugin == "counter" else shortcuts.build(root, n, run, pack)
                trust[f"{n}.0.0"] = hashlib.sha256(data).hexdigest()
                packages[f"/{plugin}-{n}.0.0.flyenv-plugin"] = data
                print("7z", n, len(data), trust[f"{n}.0.0"])
            (root / "trust.json").write_text(json.dumps(trust))
            press("install", "Installed 1.0.0")
            check("1.0.0")
            if plugin == "counter":
                press("counter", "First 13")
            else:
                catalog = shortcuts.Catalog(root, ax, press)
                catalog.create(app.pid)
            url = f"/{plugin}-2.0.0.flyenv-plugin"
            packages[url] = data[:-1]
            press("update", "Checksum rejected")
            check("1.0.0")
            if plugin == "counter":
                press("counter", "First 15")
            else:
                catalog.verify()
            # A correctly hashed archive with an invalid renderer must not replace v1.
            folder = root / f"{plugin}-2"
            (folder / "dist/render/index.js").write_text("export default null")
            packages[url] = pack(folder, 2, plugin)
            trust["2.0.0"] = hashlib.sha256(packages[url]).hexdigest()
            (root / "trust.json").write_text(json.dumps(trust))
            press("update", "Invalid page")
            check("1.0.0")
            if plugin == "counter":
                press("counter", "First 17")
            else:
                catalog.verify()
            packages[url] = data
            trust["2.0.0"] = hashlib.sha256(data).hexdigest()
            (root / "trust.json").write_text(json.dumps(trust))
            press("update", "Installed 2.0.0")
            check("2.0.0")
            if plugin == "counter":
                press("counter", "Second 16")
            else:
                catalog.edit(app.pid)
            stop()
            app = start()
            ax("wait-label", "Installed 2.0.0")
            if plugin == "counter":
                press("counter", "Second 16")
            else:
                catalog.verify()
            press("uninstall", "Not installed")
            ax("absent", control)
            assert not installed.exists() and not state.exists() and not list((root / "chunks").iterdir())
            stop()
            app = start()
            ax("wait-label", "Not installed")
            ax("absent", control)
            first = f"/{plugin}-1.0.0.flyenv-plugin"
            assert requests == [first, url, url, url]
            if plugin == shortcuts.ID:
                catalog.persisted()
                press("install", "Installed 1.0.0")
                catalog.verify()
                assert requests == [first, url, url, url, first]
                press("uninstall", "Not installed")
                ax("absent", control)
                catalog.persisted()
                assert not installed.exists() and not state.exists() and not list((root / "chunks").iterdir())
            assert digest(exe, bundle, root / "manager") == before
            print("PASS restart empty, unchanged host", before)
        finally:
            stop()
            server.shutdown()
            thread.join()


if __name__ == "__main__":
    import argparse
    parser = argparse.ArgumentParser()
    parser.add_argument("plugin", nargs="?", choices=("counter", shortcuts.ID), default="counter")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(dir="/private/tmp", prefix="flyenv-plugin-") as work:
        probe(Path(work), args.plugin)
