"""Isolate Node AppKit workflows from personal runtime manager roots."""
import json
import os
from pathlib import Path
import shutil
import subprocess

from native_window import root


def show_node_navigation(home, *, python=False):
    # Keep the registered pages used by the test visible in the virtualized sidebar.
    metadata = subprocess.check_output(["node", "--experimental-transform-types", "--input-type=module", "-e",
        'import {modules} from "./src/navigation.ts";console.log(JSON.stringify(modules.map(x=>x.id)))'],
        cwd=root, text=True)
    hidden = {module: False for module in json.loads(metadata) if module != "node"}
    hidden["redis"] = False
    hidden["hosts"] = False
    hidden["caddy"] = False
    hidden["frankenphp"] = False
    hidden["apache"] = False
    hidden["mailpit"] = False
    hidden["memcached"] = False
    hidden["php"] = False
    hidden["php-fpm"] = False
    hidden["postgresql"] = False
    hidden["mysql"] = False
    hidden["mariadb"] = False
    hidden["python"] = python
    if python:
        hidden["node"] = False
    (home / "module-visibility.json").write_text(json.dumps({"showItem": hidden, "onboardingVersion": 1}))


def application_environment(base, fnm, nvm):
    env = dict(os.environ, FNM_DIR=str(fnm), NVM_DIR=str(nvm), FLYENV_DATA_ROOT=str(base / "legacy"))
    # Keep automatic app discovery out of the user's legacy FlyEnv installation roots.
    env.pop("HOME", None)
    env["NSH_HOME"] = os.environ.get("NSH_HOME", str(Path.home() / ".nsh"))
    env["NSH_CACHE"] = os.environ.get("NSH_CACHE", str(Path.home() / "Library/Caches/nsh"))
    env["CARGO_HOME"] = str(Path.home() / ".cargo")
    env["RUSTUP_HOME"] = str(Path.home() / ".rustup")
    env["PATH"] = os.pathsep.join([str(Path(shutil.which("nsh")).parent), str(Path(shutil.which("cargo")).parent),
                                  "/opt/homebrew/bin", "/opt/local/bin", "/usr/bin", "/bin", "/usr/sbin", "/sbin"])
    return env
