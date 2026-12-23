"""Use the production macOS path selector in a disposable HOME with both legacy roots."""
import http.client
import json
from pathlib import Path
import shutil
import socket
import sys
import tempfile
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment


def screenshot(name):
    if len(sys.argv) < 2:
        return ""
    path = Path(sys.argv[1]).resolve() / (name + ".png")
    return f'await app.wait(350)\nawait app.screenshot({json.dumps(str(path))})'


with tempfile.TemporaryDirectory(prefix="flyenv-profile-") as tmp:
    home = Path(tmp).resolve()
    env = application_environment(home, home / "fnm", home / "nvm")
    env.update(HOME=str(home), ZDOTDIR=str(home), LC_ALL="en_US.UTF-8")
    env.pop("FLYENV_DATA_ROOT")
    state = home / "Library/Application Support/FlyEnv-Native-PoC"
    state.mkdir(parents=True)
    (state / "module-visibility.json").write_text('{"showItem":{},"onboardingVersion":1}')
    legacy = home / "Library/PhpWebStudy"
    newer = home / "Library/FlyEnv"
    newer.mkdir()
    binary = legacy / "app/nginx-1.28.0/sbin/nginx"
    binary.parent.mkdir(parents=True)
    shutil.copy2(shutil.which("nginx"), binary)
    row = quote(str(binary), safe="")
    quarantine = legacy / "app/.removal-fixture/package/sbin/nginx"
    other = newer / "app/nginx-1.25.1/sbin/nginx"
    for path in (quarantine, other):
        path.parent.mkdir(parents=True)
        shutil.copy2(binary, path)
    common = legacy / "server/nginx/common"
    conf = common / "conf/nginx.conf"
    conf.parent.mkdir(parents=True)
    default = conf.with_suffix(".conf.default")
    logs = common / "logs"
    logs.mkdir()
    (logs / "error.log").write_text("legacy-error-visible\n")
    (logs / "access.log").write_text("")
    private = state / "nginx/common/conf/nginx.conf"
    private.parent.mkdir(parents=True)
    private.write_text("# previous PoC\n")
    (state / "nginx/initialized").touch()
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    site = legacy / "server/vhost/nginx"
    site.mkdir(parents=True)
    (site / "local.conf").write_text(f'server {{ listen 127.0.0.1:{port}; root "{home}"; }}\n')
    conf.write_text(f'events {{}}\nhttp {{\n    keepalive_timeout 143;\n    access_log logs/access.log;\n    include {site}/*.conf;\n}}\n')
    default.write_text(conf.read_text().replace("143;", "147;"))
    with live_window("App.tsx", state, env=env, private_profile=True) as step:
        step(f'''await app.press("id:tab-errorLog")
await app.waitUntil(()=>app.texts().some(t=>t.includes("legacy-error-visible")))
await app.press("id:tab-config")
await app.waitUntil(()=>app.texts().some(t=>t.includes("keepalive_timeout 143;")))
await app.press("id:config-default")
await app.waitUntil(()=>app.texts().some(t=>t.includes("keepalive_timeout 147;")))
await app.press("id:tab-accessLog")
await app.waitUntil(()=>app.enabled("id:log-refresh"))
await app.press("id:tab-config")
await app.waitUntil(()=>app.texts().some(t=>t.includes("keepalive_timeout 147;")))
''')
        assert "keepalive_timeout 143;" in conf.read_text()
        step('''await app.press("id:config-save")
await app.waitFor("id:notice-success")
await app.press("id:notice-close")
await app.press("id:tab-service")''')
        assert conf.read_bytes() == default.read_bytes()
        conf.write_text(conf.read_text().replace("147;", "151;"))
        step(f'''await app.press("id:tab-config")
await app.waitUntil(()=>app.texts().some(t=>t.includes("keepalive_timeout 151;")))
{screenshot("legacy-config")}
await app.press("id:tab-service")
await app.waitFor("id:service-start-{row}")
expect(app.count("id:service-start-{quote(str(quarantine), safe='')}")).toBe(0)
expect(app.count("id:service-start-{quote(str(other), safe='')}")).toBe(0)
await app.press("id:service-start-{row}")
await app.waitFor("id:service-stop-{row}")
await app.waitUntil(()=>app.enabled("id:service-stop-{row}"))
await app.press("id:tab-accessLog")''')
        conn = http.client.HTTPConnection("127.0.0.1", port, timeout=4)
        conn.request("GET", "/flyenv-missing-779")
        response = conn.getresponse()
        assert response.status == 404
        response.read()
        conn.close()
        step(f'''await app.waitUntil(()=>app.texts().some(t=>t.includes("flyenv-missing-779")))
{screenshot("legacy-access")}
await app.press("id:tab-errorLog")
await app.waitUntil(()=>app.texts().some(t=>t.includes("flyenv-missing-779")))
{screenshot("legacy-error")}
await app.press("id:tab-service")
await app.press("id:service-stop-{row}")
await app.waitFor("id:service-start-{row}")''')
        for kind in ["access", "error"]:
            assert "flyenv-missing-779" in (logs / (kind + ".log")).read_text()
        assert not (logs / "nginx.pid").exists()
        assert private.read_text() == "# previous PoC\n"
        assert not (newer / "server").exists() and other.is_file() and quarantine.is_file()
        if "--catalog" in sys.argv:
            receipt = binary.parents[1] / ".flyenv-install.json"
            step('''await app.press("id:tab-versions")
await app.waitFor("label:Uninstall Nginx-1.28.0", {timeout:60000})
expect(app.shows("text:Unmanaged")).toBe(false)
await app.wait(350)
''' + screenshot("legacy-static") + '''
await app.press("id:package-1.28.0")
await app.waitFor("id:version-delete-force")
await app.press("id:version-delete-cancel")''')
            assert binary.is_file() and not receipt.exists()
            step('''await app.press("id:package-1.28.0")
await app.waitFor("id:version-delete-force")
await app.press("id:version-delete-force")
await app.waitFor("id:version-delete-input")
expect(app.enabled("id:version-delete-confirm")).toBe(false)
await app.paste("id:version-delete-input",{text:"Force Delete"})
await app.waitUntil(()=>app.enabled("id:version-delete-confirm"))
await app.press("id:version-delete-confirm")
await app.waitFor("label:Install Nginx-1.28.0", {timeout:60000})''')
            assert not binary.parents[1].exists()
            assert other.is_file() and quarantine.is_file() and conf.is_file()
            print("Legacy static release confirmed, cancelled, then removed only from the selected root.")
    print("Old config, default, clean reload, draft, downloaded binary and both live logs passed.")
