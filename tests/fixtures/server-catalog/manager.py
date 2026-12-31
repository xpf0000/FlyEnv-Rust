#!/usr/bin/env python3
"""Controlled executable for server package operations in a temporary prefix."""
import json
from pathlib import Path
import sys
import time

exe = Path(sys.argv[0])
root = exe.parent
manager = exe.name
if manager not in {"brew", "port"} or not (root / "isolated-test").is_file():
    sys.exit(120)
governance = (root / "governance").is_file()
args = sys.argv[1:]
if not args:
    sys.exit(2)
with (root / "calls").open("a") as output:
    print(manager, *args, file=output)

formulae = {"dunglas/frankenphp/frankenphp": "1.12.2", "httpd": "2.4.65", "deno": "2.9.9", "r-nacos": "0.8.6", "hashicorp/tap/consul": "2.1.1", "etcd": "3.7.4", "nginx": "1.28.0", "redis": "8.2.2", "fixture/cache/redis@7": "7.4.7",
            "postgresql": "18.4", "postgresql@17": "17.10"}
ports = {"apache2": ("2.4.64", "The extremely popular second version of the Apache http server"),
         "apache1": ("1.3.42", "Legacy Apache"),
         "consul": ("1.22.7", "Consul is a distributed service mesh to connect, secure, and configure services across any runtime platform and public or private cloud"),
         "nginx": ("1.28.0", "High-performance HTTP(S) server"),
         "redis": ("8.2.2", "Redis is an open source, advanced key-value store."),
         "redis7": ("7.4.7", "Redis is an open source, advanced key-value store."),
         "postgresql17": ("17.10", "The most advanced open-source database available anywhere.")}


def marker(name):
    return root / (manager + "-" + name.split("/")[-1])


if manager == "brew" and args[0] == "shellenv":
    print(f'export HOMEBREW_CELLAR="{root}/Cellar";')
elif manager == "brew" and args == ["tap"]:
    if (root / "franken-tapped").exists():
        print("dunglas/frankenphp")
    if (root / "rnacos-tapped").exists():
        print("r-nacos/r-nacos")
    if (root / "tapped").exists():
        print("hashicorp/tap")
elif manager == "brew" and args == ["tap", "dunglas/frankenphp"]:
    (root / "franken-tapped").touch(exist_ok=False)
elif manager == "brew" and args == ["tap", "hashicorp/tap"]:
    (root / "tapped").touch(exist_ok=False)
elif manager == "brew" and args == ["tap", "r-nacos/r-nacos"]:
    (root / "rnacos-tapped").write_text("official")
elif manager == "brew" and args == ["--prefix"]:
    print(root)
elif manager == "brew" and args == ["--cellar"]:
    (root / "Cellar").mkdir(exist_ok=True)
    print(root / "Cellar")
elif manager == "brew" and args[:3] == ["search", "-q", "--formula"]:
    search = {"/^deno$/": "deno", "/^redis@[0-9.]+$/": "fixture/cache/redis@7", "/^postgresql@[0-9.]+$/": "postgresql@17"}
    print(search[args[3]])
elif manager == "brew" and governance and args[:3] == ["info", "--json=v2", "--formula"]:
    full = args[3]
    target = full.removeprefix("homebrew/core/")
    if target == "r-nacos/r-nacos/r-nacos":
        formulae[target] = formulae["r-nacos"]
    assert len(args) == 4 and marker(target).exists()
    version = formulae[target]
    assert (root / "Cellar" / full.split("/")[-1] / version / "INSTALL_RECEIPT.json").is_file()
    row = dict(name=full.split("/")[-1], full_name=target, tap=full.rsplit("/", 1)[0],
               versions=dict(stable=version), installed=[dict(version=version)], linked_keg=version, outdated=False)
    print(json.dumps(dict(formulae=[row], casks=[])))
elif manager == "brew" and args[:3] == ["info", "--json", "--formula"]:
    if governance and (root / "hold-info").exists():
        (root / "reading-info").touch()
        deadline = time.monotonic() + 20
        while (root / "hold-info").exists() and time.monotonic() < deadline:
            time.sleep(.05)
    if governance and (root / "reject-info").exists():
        sys.exit("private-governance-formula-failure")
    if args[3:] == ["nginx"] and (root / "nginx-query-fails").exists():
        print("private-query-failure", file=sys.stderr)
        sys.exit(22)
    if args[3:] == ["r-nacos"] and (root / "rnacos-tapped").read_text() == "official":
        args[3] = "r-nacos/r-nacos/r-nacos"
        formulae[args[3]] = formulae["r-nacos"]
    if args[3:] == ["frankenphp"]:
        assert (root / "franken-tapped").is_file()
        if (root / "untrusted").exists():
            sys.exit("Refusing to load formula from untrusted tap dunglas/frankenphp")
        if (root / "franken-restricted").exists():
            sys.exit("Error: Refusing to load formula dunglas/frankenphp/frankenphp from untrusted tap dunglas/frankenphp.")
        args[3] = "dunglas/frankenphp/frankenphp"
    if args[3:] == ["consul"]:
        assert governance or (root / "tapped").is_file()
        args[3] = "hashicorp/tap/consul"
    print(json.dumps([{"full_name": name, "versions": {"stable": formulae[name]},
                       "installed": [{"version": formulae[name]}] if marker(name).exists() else [],
                       "linked_keg": None} for name in args[3:]]))
elif manager == "port" and args[:4] == ["search", "--name", "--line", "--regex"]:
    module = args[4].split("[")[0].lstrip("^")
    if module == "nginx" and (root / "port-notices").exists():
        print("Warning: port definitions are more than two weeks old, consider updating them by running 'port selfupdate'.", file=sys.stderr)
        if (root / "port-empty").exists():
            sys.exit(0)
        if (root / "port-failure").exists():
            sys.exit("private-port-failure")
        print("Warning: private catalog diagnostic", file=sys.stderr)
    for name, (version, description) in ports.items():
        if name.startswith(module):
            print(name, version, "server", description, sep="\t")
elif manager == "port" and args[0] == "installed":
    found = [name for name in args[1:] if marker(name).exists()]
    if found:
        print("The following ports are currently installed:")
        for name in found:
            print("  " + name, "@" + ports[name][0] + "_0", "(active)" if name != "redis7" else "")
    else:
        print("None of the specified ports are installed.")
elif manager == "port" and args[0] == "clean":
    assert args == ["clean", "-v", args[-1]] and args[-1] in ports
    if (root / "fail-clean").exists():
        sys.exit(23)
elif manager == "brew" and args == ["trust", "--formula", "dunglas/frankenphp/frankenphp"]:
    (root / "franken-restricted").unlink(missing_ok=True)
elif args[0] in {"install", "uninstall"}:
    action, name = args[0], args[-1]
    if manager == "brew":
        import os
        name = name.removeprefix("homebrew/core/")
        if name == "r-nacos/r-nacos/r-nacos":
            assert (root / "rnacos-tapped").read_text() == "official"
            formulae[name] = formulae["r-nacos"]
        target = name if "/" in name else "homebrew/core/" + name
        assert args == [action, "--formula", "--verbose", target] and name in formulae
        assert all(os.environ.get("HOMEBREW_" + k) == "1" for k in ("NO_AUTO_UPDATE","NO_INSTALL_CLEANUP","NO_ANALYTICS"))
    else:
        flags = ["--follow-dependents", "-v"] if action == "uninstall" else ["-v"]
        assert args == [action, *flags, name] and name in ports
    if manager == "brew" and name == "nginx" and (root / "nginx-install-fails").exists():
        (root / "failed-pty").touch()
        sys.exit(23)
    if manager == "brew" and (root / "cancel-test").is_file():
        import signal

        def cancel(*_):
            (root / "canceling").touch()
            deadline = time.monotonic() + 4
            while (root / "cancel-test").exists() and time.monotonic() < deadline:
                time.sleep(0.02)
            sys.exit(0)

        signal.signal(signal.SIGTERM, cancel)
        (root / "cancel-ready").touch()
        time.sleep(10)
        sys.exit(24)
    if (root / "pause").exists():
        (root / "waiting").touch()
        deadline = time.monotonic() + 15
        while (root / "pause").exists() and time.monotonic() < deadline:
            time.sleep(0.05)
    if governance and manager == "brew":
        receipt = root / "Cellar" / name.split("/")[-1] / formulae[name] / "INSTALL_RECEIPT.json"
        if action == "install":
            receipt.parent.mkdir(parents=True, exist_ok=False)
            receipt.write_text(json.dumps(dict(source=dict(tap=target.rsplit("/", 1)[0]))))
        else:
            receipt.unlink()
            receipt.parent.rmdir()
    if action == "install":
        marker(name).touch(exist_ok=False)
    else:
        marker(name).unlink()
else:
    sys.exit(5)
