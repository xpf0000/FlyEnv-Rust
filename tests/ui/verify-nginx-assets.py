"""Validate factory assets against the pinned original and refuse a swapped default."""
import io
from pathlib import Path
import subprocess
import tempfile
import zipfile

from native_window import live_window

legacy = Path(__file__).resolve().parents[3] / "FlyEnv"
revision = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
bundle = subprocess.check_output(["git", "-C", legacy, "show", revision + ":static/zip/macOS/nginx-common.zip"])
with tempfile.TemporaryDirectory(prefix="flyenv-nginx-assets-") as tmp:
    home = Path(tmp).resolve()
    (home / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    with live_window("App.tsx", home) as steps:
        steps('''await app.press("id:tab-config")
await app.waitFor("id:nginx-config-editor")
await app.waitUntil(() => app.enabled("id:config-default"))''')
        conf = home / "nginx/common/conf"
        with zipfile.ZipFile(io.BytesIO(bundle)) as original:
            assets = [n for n in original.namelist() if n.startswith("common/conf/")
                      and not n.endswith(("/", "/nginx.conf"))]
            assert len(assets) == 14
            expected = (original.read("common/conf/nginx.conf")
                        .replace(b"user root owner;\n", b"")
                        .replace(b"#PREFIX#/common/logs/access.log", b"logs/access.log")
                        .replace(b"keepalive_timeout  120;", b"keepalive_timeout 120;")
                        .replace(b"    include #VHostPath#/*.conf;\n", b""))
            for name in assets:
                assert (conf / Path(name).name).read_bytes() == original.read(name), name
        main = conf / "nginx.conf"
        default = conf / "nginx.conf.default"
        initial = main.read_bytes()
        assert initial == default.read_bytes() == expected
        outside = home / "outside"
        outside.write_bytes(initial.replace(b"keepalive_timeout 120;", b"keepalive_timeout 177;"))
        assert outside.read_bytes() != initial
        default.unlink()
        default.symlink_to(outside)
        steps('''await app.press("id:config-default")
await app.waitUntil(() => app.texts().some(t => t.includes("nginx.conf.default")))
expect(app.texts().some(t => t.trim() === "keepalive_timeout 120;")).toBe(true)
expect(app.texts().some(t => t.includes("keepalive_timeout 177;"))).toBe(false)''')
        assert default.is_symlink() and main.read_bytes() == initial
        print("14 original support files matched. Redirected default rejected without changing the draft.")
