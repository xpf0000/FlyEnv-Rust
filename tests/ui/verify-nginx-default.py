"""Read the current Nginx default on click, keeping the editor draft private."""
import tempfile
from pathlib import Path

from native_window import live_window

with tempfile.TemporaryDirectory(prefix="flyenv-nginx-default-") as tmp:
    home = Path(tmp)
    (home / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    conf = home / "nginx/common/conf/nginx.conf"
    default = conf.with_suffix(".conf.default")
    with live_window("App.tsx", home) as steps:
        steps('''await app.press("id:tab-config")
await app.waitFor("id:nginx-config-editor")
await app.waitUntil(() => app.enabled("id:config-default"))''')
        factory = conf.read_bytes()
        assert default.read_bytes() == factory
        changed = factory.replace(b"keepalive_timeout  120;", b"keepalive_timeout 173;")
        assert changed != factory
        default.write_bytes(changed)
        restore = '''await app.press("id:config-default")
await app.waitUntil(() => app.texts().some(t => t.trim() === "keepalive_timeout 173;"))'''
        steps(restore)
        assert conf.read_bytes() == factory
        steps('''app.onDialog(() => "Confirm")
await app.press("id:config-reload")
await app.waitUntil(() => app.texts().some(t => t.trim() === "keepalive_timeout  120;"))''')
        assert conf.read_bytes() == factory
        steps(restore + '''
await app.press("id:config-save")
await app.waitUntil(() => app.texts().some(t => t.startsWith("Saved")))''')
        assert conf.read_bytes() == default.read_bytes() == changed
    default.unlink()
    with live_window("App.tsx", home) as steps:
        steps('''await app.press("id:tab-config")
await app.waitFor("id:nginx-config-editor")
await app.waitUntil(() => app.texts().some(t => t.trim() === "keepalive_timeout 173;"))
expect(app.enabled("id:config-default")).toBe(false)''')
    assert not default.exists() and conf.read_bytes() == changed
