"""Start the desktop on a disposable original FlyEnv tree, without native setup."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import plistlib
import runpy
import subprocess
from tempfile import TemporaryDirectory
from urllib.parse import quote

from native_window import live_window, root
from packaged_window import await_result

navigation = runpy.run_path(str(Path(__file__).with_name("verify-search-navigation.py")))
plugin, engines = navigation["PLUGIN"], navigation["ENGINES"]
press, wait = plugin["press"], plugin["wait"]
order = navigation["ORDER"]


def prepare(home, *, selected=None):
    support = home / "Library/Application Support"
    user = support / "PhpWebStudy"
    run = home / "Library/PhpWebStudy"
    user.mkdir(parents=True)
    run.mkdir(parents=True)
    # The plugin test helper confines --version to this custom installation.
    custom = plugin["seed"](home)
    policy = home / "isolated.sb" if selected else None
    staged, env = plugin["profile"](home, "opensearch", "zh-CN", "light", policy_output=policy)
    env.pop("FLYENV_DATA_ROOT")
    for name in ("plugins", "plugins.json", ".plugin-install-secret"):
        (staged / name).rename(run / name)
    files = {"opensearch": [custom / "bin/opensearch"]}
    server = {"opensearch": {"current": {"path": str(custom), "version": "2.19.0"}}}
    for name, (versions, _, _) in engines["PROFILES"].items():
        files[name] = []
        for v in versions[:1] if name in ("meilisearch", "elasticsearch") else versions:
            suffix = {"meilisearch": f"meilisearch-{v}", "elasticsearch": f"elasticsearch/v{v}"}
            dist = run / "app" / suffix.get(name, f"{name}/{v}")
            binary = engines["scan_fixture"](name, dist, v)
            files[name].append(binary)
            # Retain the older selection even with a newer installed release.
            server[name] = {"current": {"path": str(dist), "version": v, "bin": str(binary)}}
    expected = run / "server/meilisearch/1.51"
    expected.mkdir(parents=True)
    entries = json.loads((root / "docs/v1/INVENTORY.json").read_text())["entries"]
    show = {e["id"][7:]: False for e in entries if e["id"].startswith("module.")}
    # OpenSearch is a plugin, so the built-in inventory alone misses it.
    show.update({name: selected is None or selected == name for name in order})
    settings = {"lang": "zh", "theme": "light", "hosts": {"write": False}, "redis": {"dirs": []},
                "common": {"showItem": show}, "opensearch": {"dirs": [str(custom)]}, "keep": [42]}
    (user / "user.json").write_text(json.dumps({"setup": settings, "server": server}))
    alternate = support / "FlyEnv/user.json"
    alternate.parent.mkdir()
    alternate.write_text("unselected profile")
    other = home / "Library/FlyEnv/plugins.json"
    other.parent.mkdir()
    other.write_text("unselected catalog")
    return user, run, env, files, expected


def rows(name, files, expected, shots):
    script = press("nav-" + name) + wait("service-controls-heading")
    for binary in files[name]:
        key = quote(str(binary), safe="")
        script += wait("service-version-" + key)
        script += f'expect(app.count("id:service-version-{key}")).toBe(1)\n'
    script += f'await app.waitUntil(()=>app.accessibility("id:select-{key}")?.selected===true)\n'
    if name == "meilisearch":
        script += plugin["displayed"](str(expected))
    if shots:
        script += f'await app.wait(350)\nawait app.screenshot({json.dumps(str(shots / (name + ".png")))})\n'
    return script


def archived_program(app):
    app = app.resolve(strict=True)
    subprocess.run(["/usr/bin/codesign", "--verify", "--deep", "--strict", app], check=True)
    info = plistlib.loads((app / "Contents/Info.plist").read_bytes())
    bundle_id = info["CFBundleIdentifier"]
    assert bundle_id == "com.flyenv.native.poc"
    program = app / "Contents/MacOS" / info["CFBundleExecutable"]
    assert program.resolve(strict=True).parent == app / "Contents/MacOS"
    assert (app / "Contents/Helpers/flyenv-plugin-worker").is_file()
    return program


def check_archive(home, user, program, env, name, paths):
    # On a cold start the single visible module scans its installations.
    # Check the release binary's own cache, with no pre-existing probe or
    # native settings. The interactive check below covers selection and UI.
    assert not any(k in env for k in ("FLYENV_POC_HOME", "FLYENV_DATA_ROOT", "FLYENV_PLUGIN_WORKER_BIN",
                                      "PORTABLE_EXECUTABLE_DIR"))
    assert env["HOME"] == env["CFFIXED_USER_HOME"] == str(home)
    cache = user / "version-cache/probes.json"
    assert not cache.exists()
    versions = engines["PROFILES"][name][0][:len(paths)]
    wanted = {str(p): v for p, v in zip(paths, versions, strict=True)}
    command = ["/usr/bin/sandbox-exec", "-f", home / "isolated.sb", program, "-ApplePersistenceIgnoreState", "YES"]
    with subprocess.Popen(command, cwd=home, env=env, start_new_session=True, stdin=subprocess.DEVNULL,
                          stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL) as child:
        def scanned():
            assert child.poll() is None, f"{name} exited early ({child.returncode})"
            if not cache.is_file():
                return False
            found = {}
            for entry in json.loads(cache.read_text())["entries"]:
                value = entry["value"]
                found[entry["key"]["path"]] = value[0] if isinstance(value, list) else value
            return all(found.get(p) == v for p, v in wanted.items())

        try:
            await_result(scanned, f"{name} did not discover the original installations")
            assert (user / name / "initialized").is_file()
            print("Packaged", name, *versions, flush=True)
        finally:
            if child.poll() is None:
                child.terminate()
                try:
                    child.wait(5)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait(5)


def run_once(home, shots=None, *, program=None, selected=None):
    user, run, env, files, expected = prepare(home, selected=selected)
    if shots:
        shots.mkdir(parents=True, exist_ok=True)

    def snapshot():
        paths = [run / ".plugin-install-secret", run / "plugins.json", *run.glob("plugins/**/*"),
                 *run.glob("app/**/*"), *home.glob("legacy/app/**/*"), home / "Library/FlyEnv/plugins.json",
                 user.parent / "FlyEnv/user.json"]
        return {p: (p.stat().st_ino, sha256(p.read_bytes()).digest()) for p in paths if p.is_file()}

    original = snapshot()
    for attempt in range(1 if program else 2):
        if program:
            check_archive(home, user, program, env, selected, files[selected])
        else:
            with live_window("App.tsx", user, env=env, private_profile=True, startup_timeout=1200) as step:
                for name in [n for n in order if n != "opensearch"] + ["opensearch"]:
                    step(rows(name, files, expected, shots if not attempt else None))
                    print("Desktop", attempt + 1, name, len(files[name]), flush=True)
        assert snapshot() == original
        assert json.loads((user / "user.json").read_text())["setup"]["keep"] == [42]
        assert all(not (user / n).exists() for n in ("plugins", "plugins.json", ".plugin-install-secret"))
        assert not (run / "user.json").exists()

    if program:
        return

    # A protected identity that is unreadable in the new session must not
    # turn into a new credential, activate unverified code, or hide built-ins.
    identity = run / ".plugin-install-secret"
    stored = identity.read_bytes()
    for problem in ("unreadable identity", "missing records"):
        if problem == "unreadable identity":
            identity.write_text("enc:unreadable")
        else:
            identity.write_bytes(stored)
            (run / "plugins.json").unlink()
        damaged = snapshot()
        with live_window("App.tsx", user, env=env, private_profile=True) as step:
            step(rows("meilisearch", files, expected, None)
                 + 'expect(app.count("id:nav-opensearch")).toBe(0)\n')
        assert snapshot() == damaged
        assert not (user / "plugins.json").exists()
        print(problem, "preserved, built-ins available", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    output = parser.add_mutually_exclusive_group()
    output.add_argument("--screenshots-dir", type=Path)
    output.add_argument("--app", type=Path, help="Check built-in probes on cold starts of an unpacked macOS archive")
    args = parser.parse_args()
    if args.app:
        program = archived_program(args.app)
        # Plugin registration can finish after the initial page selection.
        # Exercise OpenSearch by explicitly visiting its tab in the desktop test.
        for name in engines["PROFILES"]:
            with TemporaryDirectory(prefix="flyenv-profile-") as tmp:
                run_once(Path(tmp).resolve(), program=program, selected=name)
    else:
        with TemporaryDirectory(prefix="flyenv-profile-") as tmp:
            run_once(Path(tmp).resolve(), args.screenshots_dir and args.screenshots_dir.resolve())
