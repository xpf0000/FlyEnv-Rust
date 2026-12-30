"""Count actual version subprocesses across fresh macOS hosts with identical search roots."""
import argparse
import json
from pathlib import Path
import runpy
import shlex
import tempfile
import time
from urllib.parse import quote

from native_window import live_window

UI = Path(__file__).resolve().parent
ENGINES = runpy.run_path(str(UI / "verify-search-engines.py"))
PLUGIN = runpy.run_path(str(UI / "verify-opensearch-plugin.py"))
wait, press = ENGINES["wait"], ENGINES["press"]
MODULES = [*ENGINES["PROFILES"], "opensearch"]


def verify(base, module):
    if module == "opensearch":
        install = PLUGIN["seed"](base)
        second = PLUGIN["seed"](base, "2.18.0")
        home, env = PLUGIN["profile"](base, module, "en", "light", alternate=True)
        bins = [p / "bin/opensearch" for p in (install, second)]
    else:
        home = base / "Library/Application Support/FlyEnv"
        env, bins = ENGINES["isolated"](base, home, base / "legacy", module, "en", "light", False)
    counters = [base / f"count-{i}" for i in range(len(bins))]
    for item, counter in zip(bins, counters, strict=True):
        body = item.read_text()
        # The same line precedes both a normal banner and Typesense's nonzero exit.
        item.write_text(body.replace("#!/bin/sh\n", f"#!/bin/sh\nprintf x >> {shlex.quote(str(counter))}\n", 1))
    cache = home / "version-cache/probes.json"
    assert not cache.exists()
    ids = [quote(str(p), safe="") for p in bins]

    def counts():
        return [file.stat().st_size if file.exists() else 0 for file in counters]

    def scan(stage, expected):
        before = counts()
        with live_window("App.tsx", home, env=env, startup_timeout=1200, private_profile=module != "opensearch") as step:
            step(press("nav-" + module) + wait("tab-service") + press("tab-service")
                 + "".join(wait("service-version-" + name) for name in ids)
                 + 'await app.waitUntil(()=>app.enabled("id:service-refresh"))\n'
                 + ''.join(f'expect(app.count("id:service-start-{name}")).toBe(1)\n' for name in ids))
            if any(expected):
                until = time.monotonic() + 12
                while not cache.is_file() or any(str(p) not in cache.read_text() for p in bins):
                    assert time.monotonic() < until, ("missing persistent cache", counts())
                    time.sleep(.2)
                # Persistence is debounced after single-file replacement too.
                if stage == "changed":
                    time.sleep(2.5)
            else:
                time.sleep(.6)
        actual = [now - was for now, was in zip(counts(), before, strict=True)]
        print(module, stage, "2 visible, probe executions", actual, flush=True)
        assert actual == expected

    scan("cold", [1, 1])
    scan("warm", [0, 0])
    new_file = bins[1].with_name("replacement")
    new_file.write_bytes(bins[1].read_bytes() + b"\n# replaced\n")
    new_file.chmod(0o700)
    new_file.replace(bins[1])
    scan("changed", [0, 1])
    scan("reopened", [0, 0])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--module", choices=MODULES, action="append")
    args = parser.parse_args()
    for engine in args.module or MODULES:
        with tempfile.TemporaryDirectory(prefix="flyenv-profile-") as directory:
            verify(Path(directory).resolve(), engine)
