"""Exercise the Nginx configuration document with real AppKit file panels."""
from pathlib import Path
import subprocess
import tempfile

from native_window import live_window
from migration_probes import top_save_success
from nginx_window import host_pid

with tempfile.TemporaryDirectory(prefix="flyenv-nginx-panel-", dir="/tmp") as tmp:
    base = Path(tmp).resolve()
    home = base/"app"
    home.mkdir()
    (home/"module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    driver = base/"driver"
    subprocess.run(["swiftc", Path(__file__).with_name("packaged-application.swift"), "-o", driver], check=True)
    source = base/"Nginx-Input.conf"
    dest = base/"Nginx-Export"
    dest.mkdir()
    with live_window("App.tsx", home, background=False) as steps:
        steps('await app.press("id:tab-config")\nawait app.waitFor("id:nginx-config-editor")\n'
              'await app.waitUntil(()=>app.enabled("id:config-import"))')
        main = home/"nginx/common/conf/nginx.conf"
        before = main.read_bytes()
        content = before.replace(b"keepalive_timeout  120;", b"keepalive_timeout 173;")
        assert content != before
        source.write_bytes(content)

        def panel(button, action, target):
            steps(f'await app.press("id:config-{button}")')
            subprocess.run([driver, host_pid(), "nsh-app-flyenv-native-macos-host", action, target],
                           check=True, timeout=150)
            steps('await app.waitUntil(()=>app.enabled("id:config-import"))')
            assert main.read_bytes() == before

        panel("import", "cancel-open-panel", base)
        panel("import", "import-private-config", source)
        steps('await app.waitUntil(()=>app.texts().some(v=>v.trim()==="keepalive_timeout 173;"))')
        panel("export", "cancel-save-panel", base)
        steps('expect(app.count("id:notice-close")).toBe(0)')
        assert not list(dest.iterdir())
        panel("export", "export-private-config", dest)
        steps(top_save_success() + 'await app.press("id:notice-close")')
        [output] = list(dest.glob("*.conf"))
        assert output.read_bytes() == content == source.read_bytes()
        print("Cancelled panels and exported exact unsaved Nginx bytes", flush=True)
        # Use a distinct path so AppKit cannot reuse the last selected file.
        with tempfile.TemporaryDirectory(prefix="flyenv-nginx-panel-", dir="/tmp") as other:
            oversized = Path(other).resolve()/"Nginx-Input.conf"
            oversized.write_bytes(b"x" * (5*1024*1024 + 1))
            panel("import", "import-private-config", oversized)
        steps('await app.waitFor("id:notice-error")\nawait app.press("id:notice-close")')
        steps('expect(app.texts().some(v=>v.trim()==="keepalive_timeout 173;")).toBe(true)\n'
              'await app.press("id:config-save")\nawait app.waitUntil(()=>app.enabled("id:config-import"))')
        assert main.read_bytes() == content
        print("Oversized import preserved draft and main. Explicit save committed the draft.")
