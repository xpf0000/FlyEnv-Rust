"""macOS. Exercise the real startup and drawer with an unavailable Helper.

Use an isolated application root only. No approval action is pressed. The
optional Finder check requires an existing regular /private/etc/resolver/test.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
import time

from native_window import live_window
from site_window import prepare, nav, press, show_site_navigation, wait

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path, required=True)
parser.add_argument("--finder", action="store_true")
args = parser.parse_args()
out = args.screenshots_dir.resolve()
out.mkdir(exist_ok=True, parents=True)
hosts = Path("/private/etc/hosts")
resolver = Path("/private/etc/resolver/test")
unmanaged = resolver.with_name("missing.flyenv-check.invalid")


def identity(file):
    if not file.exists():
        return None
    info = file.stat()
    return info.st_ino, info.st_mtime_ns, info.st_mode, hashlib.sha256(file.read_bytes()).digest()


def snapshot():
    return identity(hosts), identity(resolver), (unmanaged.exists() or unmanaged.is_symlink())


def shot(name):
    return f'await app.wait(460)\nawait app.screenshot({json.dumps(str(out / (name + ".png")))})\n'


def finder_selection():
    # Read only the selected item's identity. Do not log any other Finder paths.
    script = """tell application "Finder"
      set itemsSelected to selection as list
      if (count of itemsSelected) is not 1 then return false
      try
        set selectedPath to POSIX path of ((item 1 of itemsSelected) as alias)
      on error messageText number code
        -- Finder can still report a previously selected, deleted test item.
        if code is -2763 or code is -1728 or code is -43 then return false
        error messageText number code
      end try
      return selectedPath is "/private/etc/resolver/test"
    end tell"""
    return subprocess.check_output(["/usr/bin/osascript", "-e", script], text=True).strip() == "true"


def wait_selection(expected):
    until = time.monotonic() + 8
    while finder_selection() != expected:
        if time.monotonic() > until:
            raise AssertionError(f"Expected Finder resolver selection to be {expected}")
        time.sleep(.1)


def inspect(step, name):
    dismissed = press("helper-question-cancel") + 'await app.waitUntil(()=>!app.shows("id:helper-question"))\n'
    single = (wait("helper-question") + 'await app.wait(350)\n'
              'expect(app.count("id:helper-question")).toBe(1)\n'
              'expect(app.texts().some(t => t.includes("Failed to read the file"))).toBe(false)\n'
              'expect(app.shows("id:message-close")).toBe(false)\n')
    step(single + shot(name + "-startup") + dismissed)
    step(nav + 'expect(app.shows("id:helper-question")).toBe(false)\n'
         + press("site-open-hosts") + single + shot(name + "-read") + dismissed
         + wait("hosts-install") + wait("hosts-refresh") + """
expect(app.shows("id:hosts-content")).toBe(false)
expect(app.accessibility("id:hosts-save").disabled).toBe(true)
expect(app.layout("id:hosts-refresh").width).toBe(32)
expect(app.layout("id:hosts-refresh").height).toBe(32)
expect(app.texts().includes("Refresh")).toBe(false)
await app.keyboard.press("mod+s")
expect(app.shows("id:helper-question")).toBe(false)
await app.hover("id:hosts-main")
""" + shot(name + "-hosts"))
    step(press("hosts-refresh") + single + dismissed + press("hosts-close")
         + press("site-dns") + wait("site-dns-reveal-test") + """
expect(app.texts().includes("FlyEnv DNS")).toBe(true)
expect(app.texts().includes("Enable FlyEnv DNS")).toBe(true)
expect(app.texts().some(t => t.toLowerCase().includes("split dns"))).toBe(false)
expect(app.count("text:test")).toBe(1)
expect(app.count("id:site-dns-reveal-test")).toBe(1)
expect(app.count("id:helper-question")).toBe(0)
""" + shot(name + "-dns"))
    if args.finder:
        assert resolver.is_file() and not resolver.is_symlink()
        if finder_selection():
            with tempfile.TemporaryDirectory(prefix="flyenv-reveal-") as temp:
                marker = Path(temp) / "before"
                marker.touch()
                subprocess.run(["/usr/bin/open", "-R", marker], check=True)
                wait_selection(False)
        step(press("site-dns-reveal-test"))
        wait_selection(True)
        print("PASS Finder selected /private/etc/resolver/test", flush=True)
    step(press("site-dns-reveal-missing.flyenv-check.invalid") + wait("site-dns-reveal-error")
         + 'expect(app.count("id:helper-question")).toBe(0)\n'
         + 'expect(app.texts().some(t=>t.includes("/private/etc/resolver/missing.flyenv-check.invalid"))).toBe(true)\n'
         + shot(name + "-missing") + press("site-dns-refresh") + wait("site-dns-reveal-test")
         + 'expect(app.count("id:site-dns-reveal-error")).toBe(0)\n' + press("site-dns-close"))


before = snapshot()
assert not before[-1], "The missing-rule fixture name is already in use"
for variant in ["enabled", "default", "disabled", "empty", "ignored", "hidden"]:
    with tempfile.TemporaryDirectory(prefix="flyenv-host-bootstrap-") as directory:
        base = Path(directory).resolve()
        home = base / "app"
        env = prepare(home, base)
        settings = home / "site-network.json"
        registry = home / "hosts/host.json"
        if variant == "hidden":
            show_site_navigation(home, hosts=False)
        if variant != "default":
            settings.write_text(json.dumps(dict(enabled=True, writeHosts=variant != "disabled", ipv6=True)))
        (home / "settings.json").write_text(json.dumps(dict(locale="en", theme="light", accent="#409eff")))
        rows = [dict(id=str(n), type="php", name=f"demo-{n}.test", root=str(base),
                     alias="missing.flyenv-check.invalid" if n == 1 else "", port=dict(nginx=18080))
                for n in (1, 2, 3)]
        if variant == "empty":
            rows = []
        if variant == "ignored":
            rows = [dict(id="1", name="localhost", alias="x.localhost ::1 127.0.0.1 *.test"),
                    dict(id="2", name="pending.test", legacyReview=True)]
        if variant == "default":
            rows = [dict(id="1", type="tomcat", name="localhost", alias="alias.test")]
        registry.write_text(json.dumps(rows))
        original = registry.read_bytes(), identity(settings)
        with live_window("App.tsx", home, env=env, startup_timeout=900) as step:
            if variant == "enabled":
                inspect(step, variant)
            elif variant in ("default", "hidden"):
                step(wait("helper-question") + press("helper-question-cancel"))
            step(wait("sidebar") + """
await app.wait(900)
expect(app.count("id:helper-question")).toBe(0)
expect(app.count("id:helper-install")).toBe(0)
""")
            mappings = home / "app.hosts.txt"
            assert mappings.is_file()
            if variant == "default":
                assert "127.0.0.1     alias.test" in mappings.read_text()
            if variant == "enabled":
                assert "127.0.0.1     demo-3.test" in mappings.read_text()
            step(press("sidebar-exit"), expect_exit=True)
        assert original == (registry.read_bytes(), identity(settings))
        assert before == snapshot()
        print("PASS", variant, "system hosts, resolver, site data and network preferences unchanged", flush=True)

# This profile has never opened the site module. An empty registry would
# already have a lease and cannot exercise the lazy initialization boundary.
with tempfile.TemporaryDirectory(prefix="flyenv-dormant-") as directory:
    base = Path(directory).resolve()
    home = base / "app"
    env = prepare(home, base)
    (home / "hosts/initialized").unlink()
    (home / "hosts").rmdir()
    show_site_navigation(home, hosts=False)
    with live_window("App.tsx", home, env=env, startup_timeout=900) as step:
        step(wait("sidebar") + """
await app.wait(1200)
expect(app.count("id:helper-question")).toBe(0)
expect(app.count("id:helper-install")).toBe(0)
""")
        assert not (home / "hosts").exists()
        step(press("sidebar-exit"), expect_exit=True)
    assert not any((home / path).exists() for path in ("hosts", "app.hosts.txt", "site-network.json"))
    assert before == snapshot()
    print("PASS dormant profile remains uninitialized", flush=True)
