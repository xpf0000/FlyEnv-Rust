"""Run the four MCP pages in a private AppKit window. No user CLI writes or client clipboard changes."""
import argparse
import concurrent.futures
import http.client
import time
import json
from pathlib import Path
import runpy
import socket
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation

helpers = runpy.run_path(str(Path(__file__).with_name("verify-temporal.py")))
wait, press, capture, selected, contains = (helpers[key] for key in ("wait", "press", "capture", "selected", "contains"))
TOKEN = "example-only-not-a-live-token"
ORIGIN = "http://127.0.0.1:9931"
READ = "list_services service_status list_log_files list_config_files list_online_versions list_sites get_database_connection_info resolve_site_runtime get_service_exec_info resolve_site_urls get_managed_file_map".split()
RISKY = "start_service stop_service restart_service create_site update_site delete_site install_service".split()
SETTLE = "await app.wait(600)\n"


def line(second, tool, args=None, error=None):
    row = dict(time=f"2026-01-01T00:00:0{second}.000Z", tool=tool, args=args or {}, success=not error)
    if error:
        row.update(error=error)
    return json.dumps(row, separators=(",", ":")) + "\n"


def profile(base, port, english):
    home = base / "app"
    audit = home / "mcp/audit.log"
    audit.parent.mkdir(parents=True)
    audit.write_text(line(1, "list_services") + line(2, "service_status", {"flag": "php"}) +
                     line(3, "start_service", {"flag": "php"}, "User declined"))
    audit.chmod(0o600)
    config = home / "mcp.json"
    config.write_text(json.dumps(dict(host="127.0.0.1", port=port, token=TOKEN,
        approval=dict.fromkeys(RISKY, "confirm"), enabledTools=READ + RISKY[:5],
        allowRemote=False, allowedOrigins=[], autoStart=False, independentService=False, maskSecrets=False)))
    config.chmod(0o600)
    show_node_navigation(home)
    prefs = home / "module-visibility.json"
    visibility = json.loads(prefs.read_text())
    visibility["showItem"].update(mcp=True, node=False)
    prefs.write_text(json.dumps(visibility))
    (home / "settings.json").write_text(json.dumps(dict(locale="en" if english else "zh-CN",
        theme="light" if english else "dark", accent="#409eff",
        editorConfig=dict(theme="vs-dark", fontSize=16, lineHeight=2))))
    return home, audit, config


def run(base, output, language, blocked, site_tools=False):
    english = language == "en"
    host, port = blocked.getsockname()
    home, audit, config = profile(base, port, english)
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base))
    accept, cancel = ("Confirm", "Cancel") if english else ("确定", "取消")
    remote = "Allow remote access" if english else "允许远程访问"

    def settings():
        return json.loads(config.read_text())

    def shot(name):
        return capture(output, f"{language}-mcp-{name}")

    def origin(value):
        return (f'await app.type("id:mcp-origin",{json.dumps(value)})\n'
                'await app.submit("id:mcp-origin")\n' + SETTLE)

    def enabled(key, value=True):
        return f'await app.waitUntil(()=>app.enabled("id:{key}")==={json.dumps(value)},{{timeout:9000}})\n'

    def answer(value):
        return f'app.onDialog(()=>"{value}")\n'

    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        print(language, "server", flush=True)
        step(f"await app.setViewport({1200 if english else 900},800)\n" + press("nav-mcp")
             + wait("mcp-control") + enabled("mcp-control")
             + f'await app.waitUntil(()=>app.value("id:mcp-token")==="{TOKEN}")\n'
             + 'await app.hover("id:mcp-tabs")\n' + shot("service"))
        if site_tools:
            step(press("tab-tools") + wait("mcp-toggle-delete_site") +
                 'await app.press("id:mcp-toggle-delete_site")\n' + SETTLE + shot("site-tools"))
            assert "delete_site" in settings()["enabledTools"]
            step(press("mcp-toggle-delete_site") + SETTLE
                 + 'await app.scroll("id:mcp-tools-scroll",-260)\n' + SETTLE + shot("site-defaults"))
            assert "delete_site" not in settings()["enabledTools"]
            return
        step(press("mcp-autoStart") + SETTLE + press("mcp-independentService") + SETTLE
             + origin(ORIGIN) + wait("mcp-remove-0") + shot("preferences"))
        saved = settings()
        assert saved["allowedOrigins"] == [ORIGIN] and saved["independentService"] and saved["autoStart"]
        step(origin("https://example.invalid/invalid") + wait("notice-close")
             + contains("exact HTTP" if english else "请输入完整") + shot("invalid-origin") + press("notice-close"))
        assert settings() == saved
        checkbox = f'await app.press("label:{remote}")\n'
        step(answer(cancel) + checkbox + f'await app.waitUntil(()=>JSON.stringify(app.dialogs()).includes("{remote}"))\n')
        assert settings() == saved
        # Confirm while stopped. Do not start until the loopback-only preference is restored.
        step(answer(accept) + checkbox + SETTLE + shot("remote-enabled"))
        assert settings()["allowRemote"]
        step(checkbox + SETTLE)
        assert not settings()["allowRemote"] and settings()["host"] == "127.0.0.1"
        step(press("mcp-control") + wait("notice-close") + enabled("mcp-host") + contains("configured port is in use" if english else "配置的端口已被占用") + shot("start-error") + press("notice-close"))
        blocked.close()
        step(press("mcp-control") + enabled("mcp-control") + enabled("mcp-host", False) + enabled("mcp-port", False)
             + wait("notice-close") + press("notice-close") + shot("running"))
        with socket.create_connection((host, port), timeout=3):
            pass
        step(press("mcp-control") + enabled("mcp-host") + wait("notice-close") + press("notice-close"))
        with socket.socket() as check:
            assert check.connect_ex((host, port)) != 0
        saved = settings()
        assert saved["autoStart"] and saved["independentService"]
        print(language, "clients", flush=True)
        step(press("tab-clientConfig") + wait("mcp-copy") + selected("http"))
        for flag, name, marker in (
                ("claudeCode", "claude", '"type": "http"'), ("antigravity", "antigravity", '"serverUrl"'),
                ("codex", "codex", "features.rmcp_client"), ("copilotCli", "copilot", '"source": "user"'),
                ("openCode", "opencode", '"type": "remote"'), ("kimi", "kimi", '"mcpServers"')):
            step(press("tab-" + flag) + selected(flag) + wait("mcp-add-" + flag) + contains(marker)
                 + contains(TOKEN) + shot("http-" + name))
        step(press("tab-stdio") + selected("stdio") + contains("FLYENV_MCP_TOKEN") + contains(str(home / "mcp/flyenv-mcp-stdio.mjs"))
             + 'expect(app.count("id:mcp-add-kimi")).toBe(0)\n' + shot("stdio"))
        assert (home / "mcp/flyenv-mcp-stdio.mjs").is_file()
        print(language, "tools", flush=True)
        toggle = "mcp-toggle-list_services"
        step(press("tab-tools") + wait(toggle) + shot("tools") + press(toggle) + SETTLE + shot("disabled"))
        assert "list_services" not in settings()["enabledTools"]
        step(press(toggle) + SETTLE)
        assert "list_services" in settings()["enabledTools"]
        for delta, name in [(950, "tools-middle"), (650, "tools-risky"), (430, "approval")]:
            step(f'await app.scroll("id:mcp-tools-scroll",{delta})\n' + SETTLE + shot(name))
        for value in ("auto", "confirm"):
            step(f'await app.press("id:mcp-policy-start_service >> id:tab-{value}")\n' + SETTLE
                 + (shot("automatic") if value == "auto" else ""))
            assert settings()["approval"]["start_service"] == value
            assert "start_service" in settings()["enabledTools"]
        print(language, "audit", flush=True)
        step(press("tab-auditLog") + wait("mcp-audit-editor") + enabled("log-clear") + shot("audit"))
        with audit.open("a") as dest:
            dest.write(line(4, "list_sites"))
        step("await app.wait(1600)\n" + shot("audit-appended") + answer(cancel) + press("log-clear") + SETTLE)
        assert "list_sites" in audit.read_text()
        step(answer(accept) + press("log-clear") + wait("notice-close") + press("notice-close") + shot("audit-cleared"))
        assert audit.read_text() == ""
        # Drive the real approval queue after the visual audit fixtures.
        step(press("tab-service") + press("mcp-control") + enabled("mcp-host", False)
             + wait("notice-close") + press("notice-close"))
        def ask():
            time.sleep(2)
            conn = http.client.HTTPConnection(host, port, timeout=12)
            try:
                body = dict(jsonrpc="2.0", id=1, method="tools/call", params=dict(
                    name="start_service", arguments=dict(flag="unknown-approval-fixture")))
                conn.request("POST", "/mcp", json.dumps(body), {
                    "Content-Type": "application/json", "Accept": "application/json, text/event-stream",
                    "Authorization": "Bearer " + TOKEN})
                response = conn.getresponse()
                assert response.status == 200
                return response.read().decode()
            finally:
                conn.close()
        choices = (cancel, "Allow Once" if english else "仅本次允许", "Always Allow" if english else "始终允许")
        with concurrent.futures.ThreadPoolExecutor(max_workers=1) as worker:
            for i, choice in enumerate(choices):
                print(language, "approval", i, flush=True)
                result = worker.submit(ask)
                step(answer(choice) + 'await app.wait(5200)\nexpect(JSON.stringify(app.dialogs()).includes("start_service")).toBe(true)\n')
                assert ("cancelled" if i == 0 else "unknown-approval-fixture") in result.result()
                assert settings()["approval"]["start_service"] == ("auto" if i == 2 else "confirm")
        step(press("mcp-control") + enabled("mcp-host") + wait("notice-close") + press("notice-close"))
        # No screenshots after regeneration.
        step(press("tab-service") + press("mcp-remove-0") + SETTLE + press("mcp-regenerate") + SETTLE)
        saved = settings()
        assert saved["allowedOrigins"] == [] and saved["token"] != TOKEN and len(saved["token"]) == 32
        print(language, "passed", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--language", choices=["en", "zh"])
    parser.add_argument("--site-tools", action="store_true")
    args = parser.parse_args()
    args.screenshots_dir.mkdir(exist_ok=True, parents=True)
    for locale in ([args.language] if args.language else ["en", "zh"]):
        with tempfile.TemporaryDirectory(prefix="flyenv-mcp-") as tmp, socket.socket() as blocker:
            try:
                blocker.bind(("127.0.0.1", 7682))
            except OSError:
                blocker.bind(("127.0.0.1", 0))
            blocker.listen(1)
            run(Path(tmp).resolve(), args.screenshots_dir.resolve(), locale, blocker, args.site_tools)
