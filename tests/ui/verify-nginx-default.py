"""Read the current Nginx default on click, keeping the editor draft private."""
import tempfile
from pathlib import Path

from native_window import live_window
from migration_probes import top_save_success
from file_toolbar import file_toolbar

with tempfile.TemporaryDirectory(prefix="flyenv-nginx-default-") as tmp:
    home = Path(tmp)
    (home / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    conf = home / "nginx/common/conf/nginx.conf"
    default = conf.with_suffix(".conf.default")
    with live_window("App.tsx", home) as steps:
        steps('''await app.setViewport(1200,800)
await app.press("id:tab-config")
await app.waitFor("id:nginx-config-editor")
await app.waitUntil(() => app.enabled("id:config-default"))
expect(app.texts().includes("Search")).toBe(false)
expect(app.count("id:config-check")).toBe(0)
expect(app.enabled("id:config-search")).toBe(true)
expect(app.enabled("id:config-reload")).toBe(true)
''' + file_toolbar(right=1200 - 63))
        factory = conf.read_bytes()
        assert default.read_bytes() == factory
        changed = factory.replace(b"keepalive_timeout  120;", b"keepalive_timeout 173;")
        assert changed != factory
        default.write_bytes(changed)
        restore = '''await app.press("id:config-default")
await app.waitUntil(() => app.texts().some(t => t.trim() === "keepalive_timeout 173;"))'''
        steps(restore)
        steps('''app.onDialog(() => "Cancel")
await app.press("id:config-reload")
expect(app.texts().some(t => t.trim() === "keepalive_timeout 173;")).toBe(true)''')
        steps('''app.onDialog(() => "Confirm")
await app.press("id:config-reload")
await app.waitUntil(() => app.texts().some(t => t.trim() === "keepalive_timeout  120;"))''')
        steps(restore)
        assert conf.read_bytes() == factory
        steps('''await app.press("id:config-save")
''' + top_save_success())
        assert conf.read_bytes() == default.read_bytes() == changed
    default.unlink()
    with live_window("App.tsx", home) as steps:
        steps('''await app.press("id:tab-config")
await app.waitFor("id:nginx-config-editor")
await app.waitUntil(() => app.texts().some(t => t.trim() === "keepalive_timeout 173;"))
expect(app.enabled("id:config-default")).toBe(false)
await app.keyboard.press("mod+f")
await app.waitFor("id:config-find")''')
    assert not default.exists() and conf.read_bytes() == changed
