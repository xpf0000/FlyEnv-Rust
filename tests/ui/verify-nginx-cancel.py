"""Hold a publisher connection before TLS so cancellation precedes publication."""
import os
from pathlib import Path
import socket
import tempfile

from native_window import live_window

with tempfile.TemporaryDirectory(prefix="flyenv-nginx-cancel-") as tmp, socket.socket() as sock:
    home = Path(tmp).resolve()
    (home / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    sock.bind(("127.0.0.1", 0))
    sock.listen()
    sock.settimeout(5)
    proxy = f"http://127.0.0.1:{sock.getsockname()[1]}"
    bypass = "localhost,127.0.0.1,api.one-env.com"
    env = dict(os.environ, HTTPS_PROXY=proxy, https_proxy=proxy, NO_PROXY=bypass, no_proxy=bypass)
    with live_window("App.tsx", home, env=env) as steps:
        steps('''await app.press("id:tab-versions")
await app.waitFor("label:Install Nginx-1.28.0", {timeout:60000})
await app.press("id:package-1.28.0")
await app.waitFor("label:Cancel Nginx-1.28.0")
expect(app.enabled("id:package-1.27.4")).toBe(false)''')
        with sock.accept()[0] as waiting:
            waiting.settimeout(3)
            assert waiting.recv(4096).startswith(b"CONNECT github.com:443 ")
            steps('''await app.press("id:tab-service")
await app.press("id:tab-versions")
await app.waitFor("label:Cancel Nginx-1.28.0")
await app.press("id:package-1.28.0")
await app.waitFor("label:Retry Nginx-1.28.0", {timeout:6000})
expect(app.enabled("id:package-1.27.4")).toBe(true)''')
            assert not waiting.recv(1)
        packages = home / "nginx/packages"
        assert not list(packages.iterdir())
        assert not list((home / "nginx/cache").glob("*.tar.xz"))
        print("Cancelled the pending request across tabs without publication or staging residue.")
