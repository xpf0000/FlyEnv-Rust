"""Check Nginx's automatic choice in an isolated AppKit window without launching a service."""
import json
from pathlib import Path
import tempfile
import time
from urllib.parse import quote

from native_window import live_window


def binary(base, name, version):
    path = base / name / "sbin/nginx"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(f'#!/bin/sh\n[ "$1" = -v ] || exit 64\necho "nginx version: nginx/{version}" >&2\n')
    path.chmod(0o700)
    return str(path)


with tempfile.TemporaryDirectory(prefix="nginx-choice-") as tmp:
    home = Path(tmp).resolve()
    (home / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    custom = home / "custom"
    latest = binary(custom, "new", "9.10.0")
    older = binary(custom, "old", "9.9.0")
    profile = home / "nginx-preferences.json"
    original = {"dirs": [str(custom)], "notes": {older: "persist"}, "selected": str(custom / "gone")}
    profile.write_text(json.dumps(original))

    def check(steps, path):
        row = "id:select-" + quote(path, safe="")
        steps(f'await app.waitUntil(()=>app.accessibility("{row}")?.selected===true,{{timeout:15000}})')
        deadline = time.monotonic() + 4
        while time.monotonic() < deadline:
            value = json.loads(profile.read_text())
            if value["selected"] == path:
                assert value == {**original, "selected": path}
                return
            time.sleep(0.05)
        raise AssertionError(f"Selection not persisted: {Path(value['selected']).name}")

    with live_window("App.tsx", home) as steps:
        steps('await app.press("id:tab-service")')
        check(steps, latest)
        binary(custom, "new", "9.8.0")
        steps('await app.press("id:service-refresh")')
        check(steps, older)
    binary(custom, "new", "9.11.0")
    saved = profile.stat().st_mtime_ns
    with live_window("App.tsx", home) as steps:
        check(steps, older)
    assert profile.stat().st_mtime_ns == saved
    print("Nginx stale preference, changed version and preserved selection passed")
