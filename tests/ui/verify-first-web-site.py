"""Test cold Nginx/Apache and optional PHP-FPM from the Sites entry on macOS."""
import argparse
import json
import os
from http.client import HTTPConnection
from pathlib import Path
import socket
import subprocess
import tempfile
import time

from native_window import live_window
from node_window import application_environment
from site_window import nav, press, show_site_navigation, wait


def port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def fill(key, value):
    return (wait(key) + f'await app.clear("id:{key}")\n'
            f'await app.paste("id:{key}",{{text:{json.dumps(str(value))}}})\n')


def serve(target, expected):
    for attempt in range(90):
        client = HTTPConnection("127.0.0.1", target, timeout=3)
        try:
            client.request("GET", "/", headers={"Host": "first.test"})
            reply = client.getresponse()
            body = reply.read()
            if reply.status == 200 and body == expected:
                return
            if attempt == 89:
                raise AssertionError((reply.status, body[:200]))
        except OSError:
            if attempt == 89:
                raise
        finally:
            client.close()
        time.sleep(0.25)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--nginx", type=Path)
    group.add_argument("--httpd", type=Path)
    parser.add_argument("--fpm", type=Path)
    args = parser.parse_args()
    binary = (args.nginx or args.httpd).resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-first-web-") as temp:
        base = Path(temp).resolve()
        home = base / "app"
        home.mkdir()
        engine = "nginx" if args.nginx else "apache"
        show_site_navigation(home, **{engine: True, "php": bool(args.fpm), "php-fpm": bool(args.fpm)})
        env = application_environment(base, base / "fnm", base / "nvm")
        env.update(HOME=str(base), PHPRC="/dev/null", PHP_INI_SCAN_DIR="")
        env["PATH"] = str(binary.parent) + os.pathsep + env["PATH"]
        project = base / "project"
        project.mkdir()
        target = port()
        expected = b"served by first site"
        if args.fpm:
            fpm = args.fpm.resolve(strict=True)
            version = subprocess.check_output([fpm, "-n", "-v"], env=env, text=True).split()[1]
            selected = base / "legacy/app" / ("php-" + version)
            for entry in ("bin/php", "sbin/php-fpm"):
                (selected / entry).parent.mkdir(parents=True)
                subprocess.run(["/bin/cp", "-c", fpm.parent.parent / entry, selected / entry], check=True)
            (project / "index.php").write_text("<?php echo 'served by first site ', PHP_VERSION;")
            expected += b" " + version.encode()
        else:
            (project / "index.html").write_bytes(expected)
        frozen = ("rebuilt App.tsx", "connected, build 2", "hot reload", "Rust code changed")
        with live_window("App.tsx", home, env=env, startup_timeout=600, reject_log=frozen) as step:
            step(nav + press("site-add") + fill("site-name", "first.test") + fill("site-root", project))
            form = fill("site-http-port", target if args.nginx else port())
            if args.httpd:
                form += press("site-extra-web") + fill("site-apache-http-port", target)
            if args.fpm:
                minor = ".".join(version.split(".")[:2])
                form += (f'if (!app.count("id:site-runtime >> text:{minor}")) {{'
                         f'await app.press("id:site-runtime");await app.press("text:{minor} >> nth=0")}}\n')
            else:
                form += ('if (!app.count("id:site-runtime >> text:Static site")) {'
                         'await app.press("id:site-runtime");await app.press("text:Static site")}\n')
            step(form + 'app.onDialog(()=>"Confirm")\n' + press("site-save") +
                 'await app.waitFor("text:first.test")\nawait app.wait(2300)\n'
                 'console.log("site result",app.texts().slice(-12))\n')
            [row] = json.loads((home / "hosts/host.json").read_text())
            assert row["name"] == "first.test" and row["port"][engine] == target
            if args.fpm:
                assert row["phpBin"] == str(selected / "sbin/php-fpm"), row["phpBin"]
            serve(target, expected)
            assert not (home / "tomcat/initialized").exists(), "site checks opened an unrelated Tomcat owner"
            pids = subprocess.check_output(["lsof", "-t", "-nP", f"-iTCP:{target}", "-sTCP:LISTEN"],
                                           text=True).splitlines()
            processes = subprocess.check_output(["ps", "-p", ",".join(pids), "-o", "command="], text=True)
            assert str(binary) in processes
            print("PASS first save", engine, target, expected.decode(), "HTTP 200")
        # Apache workers can still be draining after the NSH host exits.
        started = time.monotonic()
        while True:
            with socket.socket() as check:
                if check.connect_ex(("127.0.0.1", target)) != 0:
                    break
            if time.monotonic() - started > 5:
                raise AssertionError(f"{engine} still listening on {target} after exit")
            time.sleep(0.05)
        print(f"PASS first site listener stopped in {time.monotonic() - started:.2f}s")


if __name__ == "__main__":
    main()
