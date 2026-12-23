"""Verify confirmed cleanup of a residual directory and a real graceful-stop timeout."""
from pathlib import Path
import json
import shutil
import socket
import tempfile
import subprocess
import sys

from native_window import live_window


def remove(version):
    return f'''await app.waitFor("id:package-{version}", {{timeout:60000}})
await app.press("id:package-{version}")
await app.waitFor("id:version-delete-force")
await app.press("id:version-delete-force")
await app.waitFor("id:version-delete-input")
expect(app.enabled("id:version-delete-confirm")).toBe(false)
await app.paste("id:version-delete-input",{{text:"Force Delete"}})
await app.waitUntil(()=>app.enabled("id:version-delete-confirm"))
await app.press("id:version-delete-confirm")
'''


with tempfile.TemporaryDirectory(prefix="nginx-removal-") as tmp, socket.socket() as upstream:
    home = Path(tmp).resolve()
    (home / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    with live_window("App.tsx", home) as steps:
        steps('await app.waitFor("id:tab-service")')
    packages = home / "nginx/packages"
    for version in ("1.28.0", "1.27.4"):
        package = packages / f"nginx-{version}"
        (package / "sbin").mkdir(parents=True)
        (package / ".flyenv-install.json").write_text(json.dumps({
            "version": version, "url": f"https://nginx.org/download/nginx-{version}.tar.gz"
        }))
    binary = package / "sbin/nginx"
    shutil.copy2(shutil.which("nginx"), binary)
    (home / "nginx-preferences.json").write_text(json.dumps({"dirs": [], "selected": str(binary), "notes": {}}))
    upstream.bind(("127.0.0.1", 0))
    upstream.listen()
    upstream.settimeout(6)
    with socket.socket() as port:
        port.bind(("127.0.0.1", 0))
        addr = port.getsockname()
    conf = home / "nginx/common/conf/nginx.conf"
    conf.write_text(conf.read_text().replace("http {", f"""http {{
    server {{
        listen 127.0.0.1:{addr[1]};
        location / {{ proxy_pass http://127.0.0.1:{upstream.getsockname()[1]}; }}
    }}"""))
    row = "poc-" + subprocess.check_output([binary, "-v"], stderr=subprocess.STDOUT, text=True).strip().split("/")[-1]
    with live_window("App.tsx", home) as steps:
        if "--timeout-only" not in sys.argv:
            steps('await app.press("id:tab-versions")\n' + remove("1.28.0") +
                  'await app.waitFor("label:Install Nginx-1.28.0", {timeout:60000})')
            assert not (packages / "nginx-1.28.0").exists() and binary.is_file()
            print("Removed only the selected package with a missing executable", flush=True)
        steps(f'''await app.press("id:tab-service")
await app.waitFor("id:service-start-{row}")
await app.press("id:service-start-{row}")
await app.waitFor("id:service-stop-{row}", {{timeout:15000}})''')
        with socket.create_connection(addr, timeout=6) as downstream:
            downstream.sendall(b"GET / HTTP/1.0\r\nHost: localhost\r\n\r\n")
            with upstream.accept()[0]:
                steps('await app.press("id:tab-versions")\n' + remove("1.27.4") +
                      'await app.waitUntil(()=>app.texts().some(t=>t.includes("Waiting for active Nginx")), {timeout:15000})')
                assert binary.is_file() and (package / ".flyenv-install.json").is_file()
        print("Graceful stop timed out, binary and receipt retained", flush=True)
