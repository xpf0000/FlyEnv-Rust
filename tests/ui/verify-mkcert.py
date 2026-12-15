"""Sign private test sites from the macOS MkCert page without installing a trusted CA."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import runpy
import shutil
import subprocess
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation

ui = runpy.run_path(str(Path(__file__).with_name("verify-bun-deno.py")))
press, wait, label, action = (ui[k] for k in ("press", "wait", "label", "action"))
PIN = {
    "arm64": "c8af0df44bce04359794dad8ea28d750437411d632748049d08644ffb66a60c6",
    "x86_64": "a32dfab51f1845d51e810db8e47dcf0e6b51ae3422426514bf5a2b8302e97d4e",
}


def check_pair(env, ca, pair, names):
    cert, key = pair
    assert cert.is_file() and key.is_file() and not key.is_symlink()
    assert key.stat().st_mode & 0o077 == 0

    def openssl(*args):
        return subprocess.check_output(["/usr/bin/openssl", *args], env=env, text=True)

    openssl("verify", "-CAfile", ca / "rootCA.pem", cert)
    assert openssl("x509", "-in", cert, "-noout", "-pubkey") == openssl("pkey", "-in", key, "-pubout")
    details = openssl("x509", "-in", cert, "-noout", "-text")
    for name in names:
        assert details.count("DNS:" + name) == 1


def verify(base, binary, shots):
    home = base / "app"
    ca = base / "authority"
    runtime = base / "runtime"
    for path in [ca, runtime, home / "hosts", home / "mkcert", base / "www", base / "demo"]:
        path.mkdir(parents=True, mode=0o700)
    cache = home / "mkcert/cache"
    cache.mkdir()
    arch = "arm64" if platform.machine() == "arm64" else "amd64"
    (cache / f"versions-mac-{arch}.json").write_text(json.dumps(["1.4.4"]))
    executable = runtime / "mkcert"
    shutil.copy2(binary, executable)
    if hashlib.sha256(executable.read_bytes()).hexdigest() != PIN[platform.machine()]:
        raise ValueError("MKCERT_TEST_BIN must be the official native macOS 1.4.4 executable")
    choice = base / "second copy/mkcert"
    choice.parent.mkdir(mode=0o700)
    shutil.copy2(executable, choice)
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base), CAROOT=str(ca),
               PATH=str(runtime) + os.pathsep + env["PATH"])
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    prefs = json.loads(visibility.read_text())
    prefs["showItem"].update({"node": False, "mkcert": True})
    visibility.write_text(json.dumps(prefs))
    for owner in ("mkcert", "hosts"):
        (home / owner / "initialized").touch()
    (home / "mkcert/preferences.json").write_text(json.dumps({
        "dirs": [str(runtime), str(choice.parent)], "selected": str(executable), "notes": {},
    }))
    shop = (home / "CA/1/CA-1.crt", home / "CA/1/CA-1.key")
    api = (base / "demo/api.crt", base / "demo/api.key")
    sites = home / "hosts/host.json"
    common = dict(root=str(base / "www"), useSSL=False, autoSSL=False,
                  port={"nginx": 18101, "nginx_ssl": 18443})
    sites.write_text(json.dumps([
        dict(common, id=1, name="shop.test", alias="cdn.test, shop.test; cdn.test", ssl={}),
        dict(common, id=2, name="api.test", alias="", ssl={"cert": str(api[0]), "key": str(api[1])}),
    ]))

    def saved():
        return json.loads(sites.read_text())

    def check_saved():
        first, second = saved()
        for row, pair in ((first, shop), (second, api)):
            assert row["useSSL"] and not row["autoSSL"]
            assert (row["ssl"]["cert"], row["ssl"]["key"]) == tuple(map(str, pair))
            assert row["port"] == common["port"]

    sentinel = base / "untouched"
    sentinel.write_text("protected")

    for locale, width, theme in [("en", 1200, "light"), ("zh-CN", 900, "dark")]:
        en = locale == "en"

        def capture(state):
            name = shots / f"{locale}-{state}.png"
            return f'await app.wait(250)\nawait app.screenshot({json.dumps(str(name))})\n'

        if not en:
            check_saved()
            check_pair(env, ca, api, ["api.test"])
            api[1].unlink()
        # An unsafe second destination must leave the independent first pair usable.
        api[1].symlink_to(sentinel)
        before = sites.read_bytes()
        (home / "settings.json").write_text(json.dumps(dict(locale=locale, theme=theme, accent="#409eff")))
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(f'await app.setViewport({width},800)\n' + press("nav-mkcert")
                 + wait("select-" + quote(str(executable), safe="")) + capture("service")
                 + press("tab-versions") + wait("copy-package-1.4.4") + wait("tab-brew")
                 + 'expect(app.count("id:tab-port")).toBe(0)\n' + capture("static")
                 + press("tab-certs") + wait("mkcert-generate-2") + action("mkcert-caroot", str(ca)) + capture("certs")
                 + press("mkcert-bin") + capture("options")
                 + f'await app.press({json.dumps("text:/second copy/")})\n'
                 + label("/second copy/") + action("mkcert-caroot", str(ca))
                 + action("mkcert-cert-1", str(shop[0])) + action("mkcert-key-2", str(api[1])))
            step(press("mkcert-generate-all") + wait("mkcert-terminal")
                 + wait("mkcert-confirm") + capture("confirm"))
            assert sites.read_bytes() == before
            check_pair(env, ca, shop, ["shop.test", "cdn.test"])
            assert api[1].is_symlink() and sentinel.read_text() == "protected"
            if en:
                assert not api[0].exists()
            step(press("mkcert-confirm") + wait("mkcert-summary")
                 + label("1 succeeded, 1 failed" if en else "成功 1，失败 1") + capture("results"))
            first, second = saved()
            assert first["useSSL"] and second["useSSL"] == (not en)
            api[1].unlink()
            unchanged = shop[0].read_bytes()
            step(press("mkcert-generate-2") + wait("mkcert-confirm") + press("mkcert-confirm")
                 + wait("mkcert-summary") + label("1 succeeded, 0 failed" if en else "成功 1，失败 0")
                 + capture("retry"))
            assert shop[0].read_bytes() == unchanged
            check_pair(env, ca, api, ["api.test"])
            check_saved()
            if not en:
                step('await app.setViewport(800,800)\n' + wait("mkcert-generate-1")
                     + action("mkcert-caroot", str(ca)) + capture("minimum"))
                # The preview still lists both. Removing one must not abort the remaining row.
                sites.write_text(json.dumps(saved()[:1]))
                step(press("mkcert-generate-all") + wait("mkcert-confirm"))
                check_pair(env, ca, shop, ["shop.test", "cdn.test"])
                assert shop[0].read_bytes() != unchanged
                step(press("mkcert-confirm") + label("成功 1，失败 1"))
                assert len(saved()) == 1
                # Replacing a completed pair before confirm leaves the site disabled.
                first = saved()[0]
                first["useSSL"] = False
                sites.write_text(json.dumps([first]))
                step(press("tab-service") + press("tab-certs") + wait("mkcert-generate-1"))
                step(press("mkcert-generate-1") + wait("mkcert-confirm"))
                check_pair(env, ca, shop, ["shop.test", "cdn.test"])
                shutil.copyfile(shop[1], base / "replacement")
                (base / "replacement").replace(shop[1])
                step(press("mkcert-confirm") + label("成功 0，失败 1") + capture("changed-key"))
                assert not saved()[0]["useSSL"]
                sites.write_text("[]")
                step(press("tab-service") + press("tab-certs")
                     + label("没有启用 SSL 的主机，请先为主机启用 SSL。") + capture("empty"))
    print("PASS MkCert private CA, mixed batch, HTTPS confirmation, single-site retry and bilingual reopen")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", required=True, type=Path)
    args = parser.parse_args()
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-mkcert-appkit-") as directory:
        verify(Path(directory).resolve(), Path(os.environ["MKCERT_TEST_BIN"]).resolve(strict=True),
               args.screenshots_dir.resolve())
