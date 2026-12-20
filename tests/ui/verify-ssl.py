"""Isolated normal Tools entry. Keep each assertion group independently resumable."""
from datetime import datetime
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from native_window import live_window, root
from node_window import application_environment

OUT = root / "docs/v1/evidence/macos/sslmake"
HOST = "nsh-app-flyenv-native-macos-host"
DOMAINS = "*.mydomain.tld\nmydomain.tld"


def host_pid():
    command = subprocess.check_output(["/bin/ps", "-axo", "pid=,ppid=,command="], text=True)
    rows = [line.split(None, 2) for line in command.splitlines() if len(line.split(None, 2)) == 3]
    runners = {pid for pid, parent, args in rows if parent == str(os.getpid())
               and Path(args.split()[0]).name == "nsh" and args.split()[1:3] == ["run", "App.tsx"]}
    [pid] = [pid for pid, parent, args in rows if parent in runners
             and f"/{HOST} --dev-server " in args and "--app-id com.flyenv.native.poc" in args]
    return pid


def press(name):
    return f'await app.press("id:{name}")\n'


def fill(name, text):
    return (f'await app.clear("id:ssl-{name}")\nawait app.paste("id:ssl-{name}",{{text:{json.dumps(text)}}})\n'
            f'await app.waitUntil(()=>app.value("id:ssl-{name}")==={json.dumps(text)})\n')


def verify(cert, ca):
    def openssl(*args):
        return subprocess.check_output(["/usr/bin/openssl", *args], text=True)
    assert "OK" in openssl("verify", "-CAfile", ca, cert)
    for path in [ca, cert]:
        key = path.with_suffix(".key")
        assert key.stat().st_mode & 0o777 == 0o600
        assert openssl("x509", "-in", path, "-pubkey", "-noout") == openssl("rsa", "-in", key, "-pubout")
        info = openssl("x509", "-in", path, "-text", "-noout")
        dates = openssl("x509", "-in", path, "-dates", "-noout").splitlines()
        start, end = [datetime.strptime(x.split("=")[1], "%b %d %H:%M:%S %Y GMT") for x in dates]
        assert (end - start).days == 3650
        for token in ["2048 bit", "sha256WithRSAEncryption", "Authority Key Identifier", path.stem]:
            assert token in info, token
        if path == ca:
            for token in ["CA:TRUE", "Key Usage: critical", "Basic Constraints: critical", "Certificate Sign, CRL Sign", "Subject Key Identifier"]:
                assert token in info, token
        else:
            assert "CA:FALSE" in info and "DNS:*.mydomain.tld, DNS:mydomain.tld, IP Address:127.0.0.1" in info
            assert "Digital Signature, Non Repudiation, Key Encipherment, Data Encipherment" in info


def run(case, base):
    narrow = case == "narrow"
    home = base / "data"
    home.mkdir()
    entries = json.loads((root / "docs/v1/INVENTORY.json").read_text())["entries"]
    visible = {i["id"][7:]: i["id"] == "module.tools" for i in entries if i["id"].startswith("module.")}
    (home / "module-visibility.json").write_text(json.dumps({"showItem": visible, "onboardingVersion": 1}))
    (home / "settings.json").write_text(json.dumps(dict(locale="zh-CN" if narrow else "en",
        theme="dark" if narrow else "light", accent="#409eff")))
    env = application_environment(base, base / "fnm", base / "nvm")
    user = base / "user"
    user.mkdir()
    env.update(HOME=str(user), ZDOTDIR=str(user), CFFIXED_USER_HOME=str(user))
    folder = base / "SSL Demo"
    folder.mkdir()
    leaf = base / "FlyEnv-Positive-Leaf"
    leaf.mkdir()
    helper = base / "panel"
    if case == "panels":
        subprocess.run(["swiftc", Path(__file__).with_name("packaged-application.swift"), "-o", helper], check=True)
    with live_window("App.tsx", home, env=env, startup_timeout=900, background=case != "panels",
                     reject_log=("rebuilt App.tsx", "reloading", "connected, build 2", "PRIVATE KEY")) as step:
        def shot(name):
            step(f'await app.wait(350)\nawait app.screenshot("{OUT}/{case}-{name}.png")\n')

        def panel(control, action, path):
            with subprocess.Popen([helper, host_pid(), HOST, action, path]) as task:
                step(press("ssl-" + control + "-choose"))
                assert task.wait(timeout=25) == 0, task.returncode

        step('await app.setViewport(' + ('800,600' if narrow else '1200,800') + ')\nawait app.waitFor("id:nav-tools")\n'
             + press("nav-tools") + 'await app.waitFor("id:tools-search")\n' +
             ('await app.type("id:tools-search","SSLMake")\n' + press("tools-open-SSLMake") if narrow else press("tools-aside-SSLMake"))
             + 'await app.waitFor("id:ssl-domains")\n')
        if case in ("wide", "narrow"):
            step('for(const name of ["generate","domains","root","save"]) console.log(name,app.layout("id:ssl-"+name))\n')
            shot("default")
            step(press("ssl-generate"))
            shot("required")
            step('await app.compose("id:ssl-domains","fei")\nawait app.compose("id:ssl-domains","")\n'
                 'expect(app.value("id:ssl-domains")).toBe("")\n' + fill("domains", DOMAINS) + fill("save", "/tmp/SSL Demo"))
            shot("filled")
            if narrow:
                step('await app.setViewport(800,360)\nawait app.wait(250)\nawait app.scroll("id:ssl-scroll",500)\n'
                     'await app.wait(300)\nexpect(app.layout("id:ssl-save")?.clipped).toBe(false)\n')
            if not narrow:
                step(press("tools-favorite") + 'await app.waitFor("id:tools-aside-favorite-SSLMake")\n'
                     + press("tools-home") + press("tools-aside-favorite-SSLMake") +
                     'expect(app.value("id:ssl-save")).toBe("")\n')
            return
        make = press("ssl-generate") + 'await app.waitFor("id:ssl-alert",{timeout:15000})\n'
        step(fill("domains", DOMAINS) + fill("save", str(folder)))
        if case == "issue":
            step(fill("save", str(folder / "missing")) + press("ssl-generate") +
                 'await app.waitFor("text:Fail")\nexpect(app.enabled("id:ssl-generate")).toBe(true)\n')
            assert not list(folder.iterdir())
            step(fill("save", str(folder)) + make)
            step('expect(app.count("text:Fail")).toBe(0)\n')
            shot("prompt")
            [ca] = folder.glob("*.RootCA.crt")
            [cert] = folder.glob("*.mydomain.tld.crt")
            assert len(list(folder.iterdir())) == 9
            verify(cert, ca)
            step(press("ssl-close") + 'await app.waitUntil(()=>!app.count("id:ssl-alert"))\n')
        elif case == "panels":
            ca = folder / "Development CA.crt"
            step(fill("root", str(ca)) + make + press("ssl-close"))
            old = {p: p.read_bytes() for p in folder.iterdir()}
            (folder / ("FlyEnv-Finder-Witness-" + base.name)).touch()
            panel("save", "cancel-open-panel", base)
            step(f'expect(app.value("id:ssl-save")).toBe("{folder}")\n')
            panel("save", "choose-private-folder", leaf)
            step(f'await app.waitUntil(()=>app.value("id:ssl-save")==="{leaf}")\nawait app.clear("id:ssl-root")\n')
            panel("root", "cancel-open-panel", base)
            step('expect(app.value("id:ssl-root")).toBe("")\n')
            panel("root", "import-private-ca", ca)
            step(f'await app.waitUntil(()=>app.value("id:ssl-root")==="{ca}")\n' + make + press("ssl-accept"))
            [cert] = leaf.glob("*.crt")
            verify(cert, ca)
            assert len(list(leaf.iterdir())) == 4
            assert [p for p in old if old[p] != p.read_bytes()] == [ca.with_suffix(".srl")]
            subprocess.run([helper, host_pid(), HOST, "verify-ca-reveal", ca], check=True)
        else:
            raise ValueError(case)


for case in sys.argv[1:] or ["wide", "narrow", "issue", "panels"]:
    with tempfile.TemporaryDirectory(prefix="flyenv-ssl-", dir="/tmp") as temp:
        run(case, Path(temp).resolve())
        print(case, "passed", flush=True)
