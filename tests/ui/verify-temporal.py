"""Exercise Temporal and Temporal CLI through the normal macOS AppKit entry."""

import argparse
from dataclasses import dataclass
import json
from pathlib import Path
import runpy
import socket
import subprocess
import sys
from tempfile import TemporaryDirectory
import time
from urllib.parse import quote

from native_window import live_window, root as repo
from node_window import application_environment
from search_window import show_search_navigation


_helpers = runpy.run_path(str(repo / "tests/ui/verify-bun-deno.py"))
wait, press, label = (_helpers[name] for name in ("wait", "press", "label"))
_protocol = runpy.run_path(str(repo / "tests/ui/verify-temporal-upstream.py"))
DevPorts, ServerPorts, private_ports = (_protocol[name] for name in ("DevPorts", "ServerPorts", "private_ports"))
cli_config, server_config, ui_config = (_protocol[name] for name in ("cli_config", "server_config", "ui_config"))
call, request = (_protocol[name] for name in ("call", "request"))
start_workflow, workflow_history = (_protocol[name] for name in ("start_workflow", "workflow_history"))
verify_closed, verify_database = (_protocol[name] for name in ("verify_closed", "verify_database"))


@dataclass(frozen=True)
class Module:
    id: str
    executable: str
    releases: tuple[str, ...]

    @property
    def version(self):
        return self.releases[0]

    def binary(self, profile, managed):
        if managed:
            return profile / self.id / "packages" / f"{self.executable}-{self.version}" / self.executable
        return profile / "fixtures" / self.id / self.executable

    def config(self, profile):
        owner = profile / self.id
        if self == SERVER:
            return owner / "config" / f"temporal-v{self.version}.yaml"
        return owner / f"temporal-cli-v{self.version}.conf"

    def row(self, operation, binary):
        if binary.parent.parent.name == "packages":
            return f"{operation}-poc-{self.version}"
        return f"{operation}-{quote(str(binary), safe='')}"


SERVER = Module("temporal", "temporal-server", ("1.32.3", "1.31.6", "1.30.10", "1.29.7", "1.28.4"))
CLI = Module("temporal-cli", "temporal", ("1.10.4", "1.9.1", "1.8.3", "1.7.3", "1.6.2"))
MODULES = (SERVER, CLI)
APPEARANCES = (("en", "en", "light", 1200), ("zh", "zh-CN", "dark", 900))


def capture(output, name, settle=True):
    delay = "await app.wait(250)\n" if settle else ""
    return delay + f"await app.screenshot({json.dumps(str(output / (name + '.png')))})\n"


def error_contains(text, timeout=25000):
    quoted = json.dumps(text)
    return (f'await app.waitUntil(() => app.accessibility("id:message-error")?.label.includes({quoted}), '
            f'{{timeout:{timeout}}})\n')


def selected(tab):
    return f'await app.waitUntil(() => app.accessibility("id:tab-{tab}")?.selected === true)\n'


def no_sources():
    return ('expect(!!app.accessibility("id:tab-brew")).toBe(false)\n'
            'expect(!!app.accessibility("id:tab-port")).toBe(false)\n'
            'expect(!!app.accessibility("id:tab-sdkman")).toBe(false)\n')


def enter(module):
    return press("nav-" + module.id) + wait(module.id + "-tabs")


def appearance(home, locale, theme):
    (home / "settings.json").write_text(json.dumps({
        "locale": locale, "theme": theme, "accent": "#409eff",
        "editorConfig": {"theme": "vs-dark", "fontSize": 16, "lineHeight": 2},
    }))


def catalogs(home):
    home.mkdir(parents=True)
    show_search_navigation(home, "temporal")
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"]["temporal-cli"] = True
    visibility.write_text(json.dumps(settings))
    arch = subprocess.check_output(["/usr/bin/uname", "-m"], text=True).strip()
    cache_name = "versions-mac-arm64.json" if arch == "arm64" else "versions-mac-amd64.json"
    for module in MODULES:
        owner = home / module.id
        (owner / "cache").mkdir(parents=True)
        (owner / "initialized").touch()
        (owner / "cache" / cache_name).write_text(json.dumps(module.releases))


def clone(source, destination):
    destination.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["/bin/cp", "-c", source, destination], check=True)


def verify_empty(home, env, output):
    catalogs(home)
    for language, locale, theme, width in APPEARANCES:
        appearance(home, locale, theme)
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(f"await app.setViewport({width},800)\n")
            for module in MODULES:
                prefix = f"{language}-{module.id}"
                step(enter(module) + wait("tab-static") + selected("versions")
                     + wait("copy-package-" + module.version) + no_sources()
                     + 'await app.hover("id:tab-versions")\n'
                     + capture(output, prefix + "-no-installation-default")
                     + press("tab-service") + label("No Data" if language == "en" else "暂无数据")
                     + f'expect(!!app.accessibility("id:{module.id}-web")).toBe(false)\n'
                     + capture(output, prefix + "-no-installation-service"))
        print(f"Both empty modules opened Static first in {language}, {width}×800.", flush=True)


def save_config(module, value):
    target = json.dumps(f"id:{module.id}-config-editor")
    return (
        f"await app.paste({target},{{text:' '}})\n"
        'await app.keyboard.press("mod+a")\n'
        f'await app.paste({target},{{text:{json.dumps(value)}}})\n'
        'await app.keyboard.press("mod+s")\n'
        + wait("message-success")
        + press("message-close")
    )


def verify_config(step, home, module, text, output):
    expected = module.config(home)
    step(enter(module) + press("tab-config") + wait(module.id + "-config-editor")
         + capture(output, f"en-{module.id}-config-initial"))
    assert expected.is_file() and expected.with_suffix(expected.suffix + ".default").is_file(), expected
    step(save_config(module, text))
    assert expected.read_text() == text, expected


def verify_panel_config(step, home, ports, output):
    path = home / SERVER.id / "config/temporal-ui.yaml"
    step(enter(SERVER) + press("tab-config") + press("tab-ui") + wait("temporal-config-editor")
         + capture(output, "en-temporal-config-ui-initial"))
    assert path.is_file() and path.with_suffix(".yaml.default").is_file(), path
    body = ui_config(ports)
    step(save_config(SERVER, body))
    assert path.read_text() == body


def capture_page_states(step, output, language, module, binary):
    prefix = f"{language}-{module.id}"
    step(enter(module) + press("tab-service") + wait(module.row("service-start", binary))
         + capture(output, prefix + "-service-stopped")
         + press("tab-versions") + wait("tab-static") + wait("copy-package-" + module.version)
         + no_sources() + capture(output, prefix + "-version-static")
         + press("tab-config") + wait(module.id + "-config-editor"))
    if module == SERVER:
        step(press("tab-server") + wait("temporal-config-editor")
             + capture(output, prefix + "-config-server")
             + press("tab-ui") + wait("temporal-config-editor")
             + capture(output, prefix + "-config-ui"))
    else:
        step(capture(output, prefix + "-config"))


def capture_logs(step, output, language):
    prefix = language + "-temporal"
    step(enter(SERVER) + press("tab-logs") + wait("temporal-log-editor"))
    for stream in ("server-out", "server-error", "ui-out", "ui-error"):
        step(press("tab-" + stream) + wait("temporal-log-editor")
             + capture(output, prefix + "-log-" + stream))
    step(enter(CLI) + press("tab-logs") + wait("temporal-cli-log-editor")
         + capture(output, language + "-temporal-cli-log"))


def wait_local(description, operation, timeout=35):
    deadline = time.monotonic() + timeout
    last_error = None
    while time.monotonic() < deadline:
        try:
            return operation()
        except (OSError, ValueError, subprocess.CalledProcessError, subprocess.TimeoutExpired) as error:
            last_error = error
        time.sleep(0.25)
    raise TimeoutError(f"{description}: {last_error}")


def owned_listeners(binary, port):
    search = subprocess.run(
        ["/usr/sbin/lsof", "-anP", f"-iTCP:{port}", "-sTCP:LISTEN", "-Fp"],
        text=True, capture_output=True, timeout=3,
    )
    pids = {int(line[1:]) for line in search.stdout.splitlines() if line.startswith("p")}
    if len(pids) != 1:
        raise OSError(f"Expected one listening process on {port}, found {sorted(pids)}")
    pid = next(iter(pids))
    command = subprocess.check_output(["/bin/ps", "-ww", "-p", str(pid), "-o", "command="], text=True, timeout=3)
    assert command.startswith(str(binary) + " "), (binary, command.strip())
    search = subprocess.check_output(
        ["/usr/sbin/lsof", "-anP", "-p", str(pid), "-iTCP", "-sTCP:LISTEN", "-Fn"], text=True, timeout=3,
    )
    endpoints = [line[1:] for line in search.splitlines() if line.startswith("n")]
    assert endpoints and all(value.startswith(("127.0.0.1:", "[::1]:")) for value in endpoints), endpoints
    return pid, {int(value.rsplit(":", 1)[-1]) for value in endpoints}


def wait_stopped(ports, pids):
    def stopped():
        try:
            verify_closed(ports)
        except AssertionError as error:
            raise OSError(str(error)) from error
        for pid in pids:
            process = subprocess.run(["/bin/ps", "-p", str(pid)], capture_output=True, timeout=3)
            if process.returncode == 0:
                raise OSError(f"PID {pid} is still active")

    wait_local(f"Processes {pids} and their loopback ports to stop", stopped, timeout=12)


def verify_ui_api(port):
    media, body = request(port, "/")
    assert media == "text/html" and b"<html" in body.lower(), (media, body[:100])
    assert b"/_app/" in body or b"sveltekit" in body.lower(), body[:120]
    media, body = request(port, "/api/v1/namespaces/default")
    assert media == "application/json"
    assert json.loads(body)["namespaceInfo"]["name"] == "default"


def create_workflow_event(cli, home, port, workflow):
    try:
        return start_workflow(cli, home, port, workflow)[0]
    except subprocess.CalledProcessError:
        # A successful start can precede a readable history during startup.
        return workflow_history(cli, home, port, workflow)[0]


def run_module(step, module, binary, ports, output, language, cli, home, managed_cli):
    row = module.row("service-start", binary)
    step(enter(module) + press("tab-service") + press(row) + wait(module.id + "-web")
         + capture(output, f"{language}-{module.id}-service-running"))
    pid, active = wait_local(module.id + " listener identity", lambda: owned_listeners(binary, ports.grpc))
    expected = set(vars(ports).values())
    if module == SERVER:
        expected.remove(ports.ui)
    assert expected <= active, (module.id, sorted(expected - active))
    if module == SERVER and not managed_cli:
        # Legacy/external CLI is deliberately not an automatic namespace bootstrap source.
        try:
            call(cli, home, ports.grpc, "operator", "namespace", "describe", "--namespace", "default")
        except subprocess.CalledProcessError:
            call(cli, home, ports.grpc, "operator", "namespace", "create", "--namespace", "default")
    wait_local(module.id + " namespace", lambda: call(
        cli, home, ports.grpc, "operator", "namespace", "describe", "--namespace", "default",
    ))
    print(f"{language} {module.id} pid {pid}, loopback TCP {sorted(active)}", flush=True)
    return pid, active


def exercise_panel(step, home, ports, output, language):
    if language == "en":
        assert not (home / SERVER.id / "temporal-ui-start-error.log").exists()
        step(enter(SERVER) + press("tab-logs") + press("tab-ui-error")
             + wait("temporal-log-editor") + capture(output, "en-temporal-ui-missing-log"))
        with socket.socket() as occupant:
            occupant.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            occupant.bind(("127.0.0.1", ports.ui))
            occupant.listen()
            # Observe the first real package resolution across a subpage switch.
            step(press("tab-service") + press("temporal-web")
                 + 'if (!app.enabled("id:temporal-web")) {\n'
                 + press("tab-logs") + press("tab-service") + wait("temporal-web")
                 + 'if (!app.enabled("id:temporal-web")) {\n'
                 + capture(output, "en-temporal-ui-opening", settle=False)
                 + "}\n}\n")
            step(error_contains(f"Temporal UI port {ports.ui}", 24000)
                 + capture(output, "en-temporal-ui-error") + press("message-close"))
    else:
        step(enter(SERVER) + press("tab-service"))
    step(press("temporal-web"))
    wait_local("Temporal companion UI response", lambda: verify_ui_api(ports.ui), timeout=90)
    installed = home / SERVER.id / "web-ui/packages/ui-server-2.60.1/ui-server"
    pid, active = owned_listeners(installed, ports.ui)
    assert active == {ports.ui}, active
    step(press("temporal-web"))
    assert owned_listeners(installed, ports.ui)[0] == pid
    return pid, active


def stop_or_remove(step, module, binary, output, language, remove):
    if not remove:
        start = module.row("service-start", binary)
        step(enter(module) + press("tab-service") + press(module.row("service-stop", binary))
             + wait(start) + f'await app.waitUntil(() => app.enabled("id:{start}"), {{timeout:22000}})\n')
        return
    package = "package-" + module.version
    identifier = json.dumps("id:" + package)
    step(enter(module) + press("tab-versions") + press(package) + press("version-delete-force")
         + wait("version-delete-input") + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
         + capture(output, f"{language}-{module.id}-uninstall-running") + press("version-delete-confirm")
         + f'await app.waitUntil(() => app.accessibility({identifier})?.label.startsWith("安装 "), {{timeout:30000}})\n'
         + press("tab-service") + label("暂无数据"))
    assert not binary.parent.exists(), binary.parent
    print(f"Uninstalled the running {module.id} from its app-owned directory.", flush=True)


def install(step, module, binary, output, source):
    package = "package-" + module.version
    identifier = json.dumps("id:" + package)
    print(f"Installing {module.id} {module.version} via {source}.", flush=True)
    step(enter(module) + press("tab-versions") + press(package))
    for _ in range(6):
        # Each attached NSH test has its own 30-second ceiling.
        step(f'const action = () => app.accessibility({identifier})?.label ?? ""\n'
             'const installed = () => action().startsWith("Uninstall ")\n'
             'const failed = () => action().startsWith("Retry ")\n'
             'try { await app.waitUntil(() => installed() || failed(), {timeout:18000}) } catch {}\n'
             'if (failed()) {\n'
             '  await app.hover("text:Error")\n'
             '  await app.wait(800)\n'
             + capture(output, f"en-{module.id}-install-error", settle=False)
             + '  throw new Error(app.texts().join(" | "))\n'
             '}\n')
        if binary.is_file():
            step(f'await app.waitUntil(() => app.accessibility({identifier})?.label.startsWith("Uninstall "))\n')
            return
    raise TimeoutError(f"{module.id} {module.version} did not finish installing.")


def verify_product(base, options, env, output):
    home, probe_home = base / "installed", base / "protocol"
    probe_home.mkdir()
    catalogs(home)
    ports = private_ports(14)
    dev, service = DevPorts(*ports[:4]), ServerPorts(*ports[4:])
    print(f"Private browser addresses: http://127.0.0.1:{dev.ui}/ and http://127.0.0.1:{service.ui}/", flush=True)
    archives = (options.server_archive, options.cli_archive)
    executables = (options.server, options.cli)
    online = {module for key, module in zip(("server", "cli"), MODULES)
              if options.online_install in (key, "both")}
    managed = online | {module for module, archive in zip(MODULES, archives) if archive}
    binaries = {}
    workflows = {}
    for module, original, archive in zip(MODULES, executables, archives):
        binary = module.binary(home, module in managed)
        owner = home / module.id
        (owner / "data").mkdir()
        if archive:
            clone(archive, owner / "cache" / f"{module.executable}-{module.version}.tar.gz")
        elif module not in online:
            clone(original, binary)
            (owner / "preferences.json").write_text(json.dumps({
                "selected": str(binary), "notes": {}, "dirs": [str(binary.parent)],
            }))
        binaries[module] = binary
        workflows[module] = "flyenv-appkit-" + module.id
    if options.ui_archive:
        panel = home / SERVER.id / "web-ui"
        clone(options.ui_archive, panel / "cache/ui-server-2.60.1.tar.gz")
        (panel / "initialized").touch()

    before = {}
    for language, locale, theme, width in APPEARANCES:
        appearance(home, locale, theme)
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(f"await app.setViewport({width},800)\n")
            if language == "en":
                for module in MODULES:
                    if module in managed:
                        source = "official network transfer" if module in online else "preseeded verified cache"
                        install(step, module, binaries[module], output, source)
                if SERVER in managed:
                    samples = binaries[SERVER].parent / "config"
                    development = samples / "development.yaml"
                    assert development.is_file() and not development.is_symlink(), development
                    assert development.read_bytes() == (samples / "development-sqlite.yaml").read_bytes()
                verify_config(step, home, SERVER, server_config(home / SERVER.id / "data", service), output)
                verify_panel_config(step, home, service, output)
                verify_config(step, home, CLI,
                              cli_config(home / CLI.id / "data/dev.db", dev), output)
            for module in MODULES:
                capture_page_states(step, output, language, module, binaries[module])

            if language == "en":
                with socket.socket() as occupant:
                    occupant.bind(("127.0.0.1", dev.grpc))
                    occupant.listen()
                    step(enter(CLI) + press("tab-service") + press(CLI.row("service-start", binaries[CLI]))
                         + error_contains(f"Temporal CLI port {dev.grpc}") + press("message-close"))
            dev_pid, dev_listeners = run_module(
                step, CLI, binaries[CLI], dev, output, language, options.cli, probe_home, False,
            )
            if not options.skip_cli_browser:
                step(press("temporal-cli-web"))
            wait_local("Temporal CLI integrated UI", lambda: verify_ui_api(dev.ui))
            server_pid, server_listeners = run_module(
                step, SERVER, binaries[SERVER], service, output, language, options.cli, probe_home,
                CLI in managed,
            )
            assert dev_pid != server_pid
            assert dev_listeners.isdisjoint(server_listeners)
            for module, active in ((SERVER, service), (CLI, dev)):
                if language == "en":
                    before[module] = wait_local(module.id + " workflow start", lambda: create_workflow_event(
                        options.cli, probe_home, active.grpc, workflows[module],
                    ))
                else:
                    after = wait_local(module.id + " workflow history after restart", lambda: workflow_history(
                        options.cli, probe_home, active.grpc, workflows[module],
                    ))
                    assert after[0] == before[module]
            if language == "zh":
                print("Both SQLite workflows reopened with their original first history event.", flush=True)

            server_processes = [server_pid]
            if options.ui_archive:
                panel_pid, panel_listeners = exercise_panel(step, home, service, output, language)
                server_listeners |= panel_listeners
                server_processes.append(panel_pid)

            capture_logs(step, output, language)
            for module in MODULES:
                log = home / module.id / f"{module.id}-{module.version}-start"
                assert Path(str(log) + "-out.log").stat().st_size > 0
                assert Path(str(log) + "-error.log").is_file()
            if options.ui_archive:
                assert (home / SERVER.id / "temporal-ui-start-out.log").is_file()
                assert (home / SERVER.id / "temporal-ui-start-error.log").is_file()
            stop_or_remove(step, SERVER, binaries[SERVER], output, language, language == "zh" and SERVER in managed)
            wait_stopped(server_listeners, server_processes)
            assert workflow_history(options.cli, probe_home, dev.grpc, workflows[CLI])[0] == before[CLI]
            stop_or_remove(step, CLI, binaries[CLI], output, language, language == "zh" and CLI in managed)
            wait_stopped(dev_listeners, [dev_pid])
        for name in ("default.db", "visibility.db"):
            verify_database(home / SERVER.id / "data" / name)
        verify_database(home / CLI.id / "data/dev.db")
        print(f"{language} both normal service flows, logs and SQLite workflow history verified.", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    for flag in ("server", "cli", "server-archive", "cli-archive", "ui-archive"):
        parser.add_argument("--" + flag, type=Path)
    parser.add_argument("--online-install", choices=("server", "cli", "both"),
                        help="download these versions through the normal Static tab instead of seeding their archives")
    parser.add_argument("--skip-cli-browser", action="store_true",
                        help="check the built-in CLI web API without opening a browser tab")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--empty-only", action="store_true")
    modes.add_argument("--skip-empty", action="store_true")
    options = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("This probe opens the real macOS AppKit application.")
    if not options.empty_only and not (options.server and options.cli):
        parser.error("--server and --cli must be previously verified official executables.")
    if options.online_install and options.empty_only:
        parser.error("--online-install requires the installed workflow.")
    if (options.online_install in ("server", "both") and options.server_archive
            or options.online_install in ("cli", "both") and options.cli_archive):
        parser.error("Omit the preseeded archive for each selected online installation.")
    for name in ("server", "cli", "server_archive", "cli_archive", "ui_archive"):
        arg = getattr(options, name)
        if arg:
            path = arg.resolve(strict=True)
            if not path.is_file():
                parser.error(f"{name} must be a regular file.")
            setattr(options, name, path)
    output = options.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-temporal-appkit-") as temporary:
        base = Path(temporary).resolve()
        env = application_environment(base, base / "fnm", base / "nvm")
        if not options.skip_empty:
            verify_empty(base / "empty", env, output)
        if not options.empty_only:
            verify_product(base, options, env, output)
