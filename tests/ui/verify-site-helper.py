"""Opt-in macOS UI test. Requires a backed-up Helper and authorized temporary system changes.

Use only with an isolated, disposable data root. The operator must restore the
previous Helper, launchd job and original hosts after the run. The harness
never grants admin rights and never reads or records the Helper key.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import time
import uuid

from native_window import live_window
from site_window import nav, prepare, press, wait

hosts = Path("/private/etc/hosts")
routes = Path("/private/etc/resolver")
policy = Path("/Library/Application Support/FlyEnv/Helper/policy.json")
confirm = 'app.onDialog(()=>"Confirm")\n'
frozen = ("rebuilt App.tsx", "Rust code changed")


def eventually(predicate, *, timeout=12):
    until = time.monotonic() + timeout
    while time.monotonic() < until:
        if predicate():
            return
        time.sleep(.15)
    raise AssertionError(f"System state mismatch at {predicate.__code__.co_firstlineno}")


def lookup(domain):
    try:
        return {addr[4][0] for addr in socket.getaddrinfo(domain, 80)}
    except socket.gaierror:
        return set()


def dig(domain, kind, tcp=False):
    mode = "+tcp" if tcp else "+notcp"
    return subprocess.check_output(["/usr/bin/dig", "@127.0.0.1", "-p", "1053",
                                    "+short", "+tries=1", "+time=1", mode, domain, kind],
                                   text=True).strip()


def field(name, value):
    return wait(name) + f'await app.clear("id:{name}")\nawait app.paste("id:{name}",{{text:{json.dumps(value)}}})\n'


def run(home, output):
    base = home / "fixture"
    base.mkdir()
    env = prepare(home, base)
    (home / "settings.json").write_text(json.dumps(dict(locale="en", theme="light", accent="#409eff")))
    name = "fe-" + uuid.uuid4().hex[:12] + ".invalid"
    alias = "alias." + name
    renamed = "new." + name
    new_alias = "replacement." + name
    registered = [name, alias, renamed, new_alias]
    initial = hosts.read_bytes()
    foreign = routes / "test"
    preserved = foreign.read_bytes() if foreign.exists() else None
    assert all(n.encode() not in initial and not (routes / n).exists() for n in registered)
    prefs = home / "site-network.json"
    def private(names, ipv6=True):
        addresses = ("127.0.0.1", "::1") if ipv6 else ("127.0.0.1",)
        assert (home / "app.hosts.txt").read_bytes() == "\n".join(
            f"{ip}     {domain}" for domain in sorted(names) for ip in addresses).encode()
    def settings(dns, write, ipv6=True):
        return prefs.exists() and json.loads(prefs.read_text()) == dict(enabled=dns, writeHosts=write, ipv6=ipv6)
    def shot(label):
        return f'await app.wait(450)\nawait app.screenshot({json.dumps(str(output / (label + ".png")))})\n'
    def check_route(n):
        content = (routes / n).read_text()
        assert "nameserver 127.0.0.1" in content and "port 1053" in content and "# FlyEnv site DNS v1 " in content
    def absent():
        return all(not (routes / n).exists() and n.encode() not in hosts.read_bytes() for n in registered)
    def mapped(names, ipv6):
        content = hosts.read_text()
        assert content.count("#X-HOSTS-BEGIN#") == 1 and content.count("#X-HOSTS-END#") == 1
        block = content.split("#X-HOSTS-BEGIN#")[1].split("#X-HOSTS-END#")[0].splitlines()
        for n in names:
            assert "127.0.0.1     " + n in block and ("::1     " + n in block) == ipv6
    def report(text):
        print("PASS", text, hashlib.sha256(hosts.read_bytes()).hexdigest(), flush=True)
    def window():
        return live_window("App.tsx", home, env=env, startup_timeout=900, reject_log=frozen)
    with window() as step:
        step(nav)
        step(press("site-add") + field("site-name", "http://" + name + ":18083/")
             + field("site-alias", alias) + field("site-root", str(base)) + confirm + press("site-save")
             + 'await app.waitUntil(()=>!app.count("id:site-save"),{timeout:15000})\n')
        row, = json.loads((home / "hosts/host.json").read_text())
        identity = str(row["id"])
        assert row["name"] == name and row["alias"] == alias
        private([name, alias])
        menu = press("site-menu-" + identity)
        step(press("site-dns") + wait("site-helper-install") + wait("site-dns-enable") + shot("before"))
        assert hosts.read_bytes() == initial
        print("Requesting the system install prompt via the DNS toggle", flush=True)
        step(confirm + press("site-dns-enable"))
        # The macOS system prompt is owned by the operator, outside the NSH
        # test session (which limits a single attached step to 30 seconds).
        deadline = time.monotonic() + 124
        while time.monotonic() < deadline:
            if policy.is_file() and json.loads(policy.read_text())["dataRoot"] == str(home):
                break
            time.sleep(.25)
        step('await app.waitUntil(()=>app.enabled("id:site-dns-close"),{timeout:15000})\n' + shot("authorized"))
        installed = json.loads(policy.read_text())
        assert installed["version"] == 51 and installed["dataRoot"] == str(home)
        assert Path("/private/var/run/flyenv-helper/helper.sock").is_socket()
        subprocess.run(["launchctl", "print", "system/com.flyenv.helper"], stdout=subprocess.DEVNULL, check=True)
        assert settings(True, False) and hosts.read_bytes() == initial
        private([name, alias])
        for domain in (name, alias):
            check_route(domain)
            eventually(lambda: "127.0.0.1" in lookup(domain))
            assert dig(domain, "A") == "127.0.0.1" and dig(domain, "AAAA", True) == "::1"
        assert not dig("unregistered." + name, "A")
        report("v51 installed from the site panel, DNS-only via system, UDP A, TCP AAAA, negative lookup")
        step(press("site-dns-close"))
        if b"#X-HOSTS-BEGIN#" in initial:
            # A new binding must leave a previous instance's block alone.
            # Explicit, digest-checked synchronization is the handover.
            step(press("site-enable-hosts") + 'await app.wait(450)\n'
                 + 'await app.waitUntil(()=>app.enabled("id:site-enable-hosts"))\n'
                 + 'expect(app.count("id:site-enable-ipv6")).toBe(0)\n')
            assert settings(True, False) and hosts.read_bytes() == initial
            # The cold handover warning briefly covers the hosts toolbar.
            step('await app.waitUntil(()=>!app.count("id:notice-error"),{timeout:15000})\nawait app.wait(800)\n')
            step(press("site-open-hosts") + wait("hosts-close"))
            step(wait("hosts-sync") + press("hosts-mergedFile")
                 + 'app.onDialog(()=>"Cancel")\n' + press("hosts-sync")
                 + 'await app.waitUntil(()=>app.enabled("id:hosts-close"))\n')
            assert hosts.read_bytes() == initial
            step(confirm + press("hosts-sync") + 'await app.waitUntil(()=>app.enabled("id:hosts-close"))\n'
                 + press("hosts-close"))
            mapped([name, alias], True)
            report("prior binding preserved until reviewed and explicitly synced")
        step(press("site-enable-hosts") + wait("site-enable-ipv6") + shot("both"))
        eventually(lambda: settings(True, True))
        mapped([name, alias], True)
        step(press("site-enable-ipv6") + 'await app.waitUntil(()=>app.enabled("id:site-enable-hosts"))\n')
        eventually(lambda: settings(True, True, False))
        mapped([name, alias], False)
        private([name, alias], False)
        assert not dig(alias, "AAAA", True)
        report("both enabled and IPv6 switched off")
        step(menu + press("site-edit-" + identity) + field("site-name", renamed) + field("site-alias", new_alias)
             + confirm + press("site-save") + 'await app.waitUntil(()=>!app.count("id:site-save"),{timeout:15000})\n')
        for domain in (renamed, new_alias):
            check_route(domain)
            assert dig(domain, "A") == "127.0.0.1"
        for domain in (name, alias):
            assert not (routes / domain).exists() and not dig(domain, "A")
        mapped([renamed, new_alias], False)
        private([renamed, new_alias], False)
        report("automatic replacement of both names, no stale answers")
        step(press("site-open-hosts") + wait("hosts-save") + press("hosts-plannedEntries") + shot("entries")
             + press("hosts-currentFile") + wait("hosts-content"))
        before = hosts.read_bytes()
        comment = "# FlyEnv UI probe " + name + "\n"
        step(f'await app.paste("id:hosts-content",{{text:{json.dumps(comment)}}})\n'
             + f'expect(app.value("id:hosts-content").startsWith({json.dumps(comment)})).toBe(true)\n'
             + 'app.onDialog(()=>"Cancel")\n' + press("hosts-save")
             + 'await app.waitUntil(()=>app.enabled("id:hosts-save"))\n')
        assert hosts.read_bytes() == before
        step(confirm + press("hosts-save") + 'await app.waitUntil(()=>app.enabled("id:hosts-clear"))\n')
        assert hosts.read_bytes() == comment.encode() + before
        report("manual cancellation, confirmed system file save")
        step('const clean = app.value("id:hosts-content").slice(' + str(len(comment)) + ')\n'
             + 'await app.paste("id:hosts-content",{text:" "})\nawait app.keyboard.press("mod+a")\n'
             + 'await app.paste("id:hosts-content",{text:clean})\nexpect(app.value("id:hosts-content")===clean).toBe(true)\n'
             + confirm + press("hosts-save") + 'await app.waitUntil(()=>app.enabled("id:hosts-clear"))\n')
        assert hosts.read_bytes() == before
        step(confirm + press("hosts-clear") + 'await app.waitUntil(()=>app.enabled("id:hosts-sync"))\n')
        assert b"#X-HOSTS-BEGIN#" not in hosts.read_bytes() and comment.encode() not in hosts.read_bytes()
        step(confirm + press("hosts-sync") + 'await app.waitUntil(()=>app.enabled("id:hosts-close"))\n' + press("hosts-close"))
        mapped([renamed, new_alias], False)
        report("manual restore, clear and sync")
        step(confirm + press("sidebar-exit"), expect_exit=True)
    eventually(absent)
    private([renamed, new_alias], False)
    assert settings(True, True, False)
    report("shutdown released routes and block, persisted settings")
    with window() as step:
        step(nav + wait("site-enable-ipv6") + press("site-dns") + wait("site-dns-enable") + shot("restarted")
             + 'expect(app.count("id:site-helper-install")).toBe(0)\n')
        mapped([renamed, new_alias], False)
        assert dig(renamed, "A", True) == "127.0.0.1" and not dig(new_alias, "AAAA")
        step(press("site-dns-enable") + 'await app.waitUntil(()=>app.enabled("id:site-dns-close"))\n' + press("site-dns-close"))
        eventually(lambda: settings(False, True, False))
        mapped([renamed, new_alias], False)
        assert all(not (routes / n).exists() for n in registered)
        report("restart without re-enrollment and hosts-only")
        step(press("site-dns") + press("site-dns-enable") + 'await app.waitUntil(()=>app.enabled("id:site-dns-close"))\n'
             + press("site-dns-close") + confirm + menu + press("site-remove-" + identity)
             + 'await app.waitUntil(()=>!app.count("id:site-menu-' + identity + '"))\n')
        eventually(absent)
        private([])
        assert settings(True, True, False)
        step(press("site-dns") + wait("site-dns-state") + shot("empty") + press("site-dns-enable")
             + 'await app.waitUntil(()=>app.enabled("id:site-dns-close"))\n' + press("site-dns-close")
             + press("site-enable-hosts") + 'await app.waitUntil(()=>!app.count("id:site-enable-ipv6"))\n')
        assert settings(False, False, False)
        step(confirm + press("sidebar-exit"), expect_exit=True)
    assert (foreign.read_bytes() if foreign.exists() else None) == preserved
    assert absent()
    report("last site deleted, settings disabled, pre-existing .test untouched")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--allow-temporary-system-changes", action="store_true", required=True)
    args = parser.parse_args()
    root = Path(os.environ["FLYENV_TEST_SITE_NETWORK"]).resolve(strict=True)
    if (sys.platform != "darwin" or os.getuid() == 0 or root.parent != Path("/private/tmp")
            or not root.name.startswith("flyenv-live-") or root.stat().st_uid != os.getuid()
            or not (root / ".disposable-site-network").is_file()
            or set(root.iterdir()) != {root / ".disposable-site-network"}):
        parser.error("A fresh, marked, disposable data root is required")
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    run(root, args.screenshots_dir.resolve())
