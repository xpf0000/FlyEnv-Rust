"""Disposable desktop profiles for the five Service Governance pages."""
import json
import os
from pathlib import Path
import platform
import shlex
import shutil
import subprocess
from urllib.parse import quote

from native_window import root as repository
from node_window import application_environment
from search_window import show_search_navigation

PROFILES = {
    "consul": (("2.1.1", "2.0.3"), "consul", "Consul v{}"),
    "etcd": (("3.7.1", "3.6.14"), "etcd", "etcd Version: {}"),
    "rnacos": (("0.8.6", "0.7.10"), "rnacos", "rnacos v{}"),
    "temporal": (("1.31.2", "1.30.6"), "temporal-server", "temporal version {}"),
    "temporal-cli": (("1.8.1", "1.7.3"), "temporal", "temporal version {} (Server 1.31.2)"),
}
CONFIG = {
    "consul": ("consul-2.json", "consul-2.default", '{\n  "server": true\n}\n'),
    "etcd": ("etcd.yaml", "etcd.yaml.default", 'name: "etcd-flyenv-test"\n'),
    "rnacos": ("rnacos.env", None, "RNACOS_HTTP_PORT=8848\n"),
    "temporal": ("config/temporal-v1.31.2.yaml", "config/temporal-v1.31.2.yaml.default", "log:\n  level: info\n"),
    "temporal-cli": ("temporal-cli-v1.8.1.conf", "temporal-cli-v1.8.1.conf.default", "ui-port=8233\n"),
}
SIZES = [(1200, "en", "light"), (800, "zh", "dark"), (1480, "zh", "light")]


def put(path, content):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content if isinstance(content, str) else json.dumps(content))


def wait(name, timeout=25000):
    return f'await app.waitFor("id:{name}",{{timeout:{timeout}}})\n'


def press(name):
    return wait(name) + f'await app.press("id:{name}")\n'


def key(path):
    return quote(str(path), safe="")


def profile(base, module, *, lang="en", theme="light", visible=None):
    home = base / "Library/Application Support/FlyEnv"
    run = base / "legacy"
    home.mkdir(parents=True, exist_ok=True)
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base),
               HOMEBREW_NO_AUTO_UPDATE="1", CARGO_BUILD_JOBS="2")
    env.pop("PORTABLE_EXECUTABLE_DIR", None)
    env.pop("FLYENV_LEGACY_ROOT", None)
    show_search_navigation(home, module)
    if visible:
        visibility = home / "module-visibility.json"
        doc = json.loads(visibility.read_text())
        doc["showItem"].update({item: True for item in visible})
        put(visibility, doc)
    put(home / "settings.json", dict(locale="zh-CN" if lang == "zh" else "en", theme=theme, accent="#409eff",
                                    editorConfig=dict(theme="vs-dark", fontSize=16, lineHeight=2)))
    return home, run, env


def use_desktop_json(home):
    visibility = home / "module-visibility.json"
    settings = home / "settings.json"
    show = json.loads(visibility.read_text())["showItem"]
    data = json.loads(settings.read_text())
    data["lang"] = data.pop("locale")
    data.update(common=dict(showItem=show), untouched=17)
    put(home / "user.json", dict(setup=data))
    visibility.unlink()
    settings.unlink()


def catalog(home, module, versions):
    put(home / module / "initialized", "")
    arch = "arm64" if platform.machine() == "arm64" else "amd64"
    put(home / module / "cache" / f"versions-mac-{arch}.json", versions)


def installed(run, module, distribution=None, versions=None):
    defaults, exe, banner = PROFILES[module]
    versions = versions or defaults
    bins = []
    for version in versions:
        target = run / "app" / module / version
        binary = target / exe
        if distribution:
            source = Path(distribution) / module / version
            target.mkdir(parents=True, exist_ok=True)
            # Use only release files. A previous etcd member can live next to the executable.
            for entry in source.iterdir():
                if entry.name.endswith(".etcd") or entry.name in (".DS_Store", ".flyenv-install.json"):
                    continue
                subprocess.run(["cp", "-cR", entry, target], check=True)
            assert binary.is_file()
        else:
            put(binary, f"#!/bin/sh\necho '{banner.format(version)}'\n")
            binary.chmod(0o755)
        bins.append(binary)
    return bins


def controlled_managers(base, env):
    folder = base / "controlled"
    (folder / "Cellar").mkdir(parents=True)
    for marker in ["isolated-test", "governance"]:
        (folder / marker).touch()
    for name in ["brew", "port"]:
        shutil.copyfile(repository / "tests/fixtures/server-catalog/manager.py", folder / name)
        (folder / name).chmod(0o700)
    policy = ('(version 1)(allow default)(deny network-outbound (remote ip "*:*"))'
              '(allow network-outbound (remote ip "localhost:*"))'
              '(deny file-write* (subpath "/opt/homebrew") (subpath "/usr/local") (subpath "/opt/local"))'
              '(deny process-exec (regex #"/(brew|port|nanobrew|nb)$"))'
              f'(allow process-exec (subpath {json.dumps(str(folder))}))')
    wrapper = folder / "nsh"
    wrapper.write_text('#!/bin/sh\nexec /usr/bin/sandbox-exec -p ' + shlex.quote(policy)
                       + ' ' + shlex.quote(shutil.which("nsh")) + ' "$@"\n')
    wrapper.chmod(0o700)
    env.update(PATH=str(folder) + os.pathsep + env["PATH"], CARGO_NET_OFFLINE="true",
               HOMEBREW_CACHE=str(base / "cache"), XDG_CONFIG_HOME=str(base / "xdg"))
    for name in ["brew", "port", "nsh"]:
        assert shutil.which(name, path=env["PATH"]) == str(folder / name)
    return folder


def fixture(base, module, size, empty=False, *, data_root=None):
    width, lang, theme = size
    home, run, env = profile(base, module, lang=lang, theme=theme)
    if data_root is not None:
        run = data_root
        env["FLYENV_DATA_ROOT"] = str(run)
    versions, _, _ = PROFILES[module]
    catalog(home, module, versions)
    manager = base / "tools/bin"
    (manager.parent / "Cellar").mkdir(parents=True, exist_ok=True)
    formula = "r-nacos" if module == "rnacos" else module
    tap = {"consul": "hashicorp/tap", "rnacos": "r-nacos/r-nacos"}.get(module, "homebrew/core")
    full = f"{tap}/{formula}" if tap != "homebrew/core" else formula
    rows = [dict(name=formula, full_name=full, tap=tap, installed=[], versions=dict(stable=versions[0]))]
    for tool in ("brew", "port"):
        launcher = manager / tool
        put(launcher, """#!/bin/sh
prefix=$(dirname "$(dirname "$0")")
case "$1" in
    --cellar) echo "$prefix/Cellar" ;;
    --prefix) echo "$prefix" ;;
    info) echo 'CATALOG' ;;
    search) if [ "$(basename "$0")" = port ]; then
      printf 'consul\\t2.1.1\\tserver\\tConsul is a distributed service mesh to connect, secure, and configure services across any runtime platform and public or private cloud\\n'
      else echo 'FORMULA'; fi ;;
    tap) [ "$#" = 1 ] && echo 'TAP' ;;
    installed|version) exit 0 ;;
    *) exit 1 ;;
esac
""".replace("CATALOG", json.dumps(rows)).replace("FORMULA", full).replace("TAP", tap))
        launcher.chmod(0o755)
    env["PATH"] = str(manager) + os.pathsep + env["PATH"]
    bins = [] if empty else installed(run, module)
    if bins:
        server = run / "server" / module
        live, default, text = CONFIG[module]
        put(server / live, text)
        if default:
            put(server / default, text)
        if module == "temporal":
            for ext in ["", ".default"]:
                put(server / ("config/temporal-ui.yaml" + ext), "port: 8233\n")
        names = ["consul.log"] if module == "consul" else [
            f"{module}-{versions[0]}-start-{channel}.log" for channel in ("out", "error")]
        if module == "temporal":
            names.extend(["temporal-ui-start-out.log", "temporal-ui-start-error.log"])
        for name in names:
            put(server / name, name + " ready\n")
    return home, run, env, bins


def live_fixture(base, module, size, releases, *, groups=False, switch=False, versions=None):
    """Install only verified publisher binaries, with fresh data and private ports."""
    from contextlib import ExitStack
    import runpy
    import socket
    spec = runpy.run_path(str(Path(__file__).with_name("verify-temporal-upstream.py")))
    width, language, theme = size
    home, run, env = profile(base, module, lang=language, theme=theme, visible=["startup-group"] if groups else [])
    use_desktop_json(home)
    # R-Nacos 0.7.10 cannot honor SDK and console bind addresses. Keep the
    # older program for discovery and the no-listener sandbox, not a live switch.
    versions = versions or (("0.8.9", "0.8.6") if switch and module == "rnacos" else PROFILES[module][0])
    bins = installed(run, module, releases, versions)
    catalog(home, module, versions)
    folder = run / "server" / module
    live, default, _ = CONFIG[module]
    if module == "consul":
        with ExitStack() as stack:
            ports = {}
            for name in ["http", "server", "serf_lan", "serf_wan", "dns"]:
                listener = stack.enter_context(socket.socket())
                listener.bind(("127.0.0.1", 0))
                ports[name] = listener.getsockname()[1]
                if name in ["serf_lan", "serf_wan", "dns"]:
                    udp = stack.enter_context(socket.socket(type=socket.SOCK_DGRAM))
                    udp.bind(("127.0.0.1", ports[name]))
        config = json.dumps(dict(server=True, bootstrap_expect=1, client_addr="127.0.0.1", ui_config=dict(enabled=True),
                                 node_name="governance-window", disable_update_check=True,
                                 ports=dict(ports, https=-1, grpc=-1, grpc_tls=-1)), indent=2)
        checked = list(ports.values())
    elif module == "etcd":
        client, peer = checked = spec["private_ports"](2)
        config = ('name: "etcd-flyenv-test"\n'
                  f'listen-client-urls: "http://0.0.0.0:{client}"\nlisten-peer-urls: "http://0.0.0.0:{peer}"\n'
                  f'advertise-client-urls: "http://127.0.0.1:{client}"\n'
                  f'initial-advertise-peer-urls: "http://127.0.0.1:{peer}"\n'
                  'log-level: "info"\nlog-outputs: ["stdout"]')
    elif module == "rnacos":
        http, grpc, console = checked = spec["private_ports"](3)
        config = (f"RNACOS_HTTP_PORT={http}\nRNACOS_GRPC_PORT={grpc}\nRNACOS_HTTP_CONSOLE_PORT={console}\n"
                  "RNACOS_SDK_HOST=127.0.0.1\nRNACOS_CONSOLE_HOST=127.0.0.1\nRUST_LOG=info\n")
        put(folder / "rnacos.conf", f'RNACOS_HTTP_CONSOLE_PORT="{console}"\n')
    else:
        data = folder / "data"
        data.mkdir(parents=True, mode=0o700)
        if module == "temporal":
            ports = spec["ServerPorts"](*spec["private_ports"](10))
            config = spec["server_config"](data, ports)
            checked = [ports.grpc, ports.http]
            for suffix in ["", ".default"]:
                put(folder / ("config/temporal-ui.yaml" + suffix), spec["ui_config"](ports))
        else:
            ports = spec["DevPorts"](*spec["private_ports"](4))
            config = spec["cli_config"](data / "dev.db", ports)
            checked = [ports.grpc, ports.http, ports.ui]
        for file in [live, default]:
            put(folder / file.replace(versions[0], versions[1]), config)
    put(folder / live, config)
    if default:
        put(folder / default, config)
    return home, run, env, bins, checked


def checked_owner(run, module, binary, ports):
    owner = run / "server" / module / (module + ".pid")
    registry = run / "server/pid" / (module + ".pid")
    pid = int(owner.read_text().strip())
    assert int(registry.read_text()) == pid > 1
    command = subprocess.check_output(["/bin/ps", "-p", str(pid), "-o", "command="], text=True)
    assert str(binary) in command, command
    for port in ports:
        found = subprocess.check_output(["/usr/sbin/lsof", "-a", "-tiTCP:" + str(port), "-sTCP:LISTEN"], text=True)
        assert found.strip() == str(pid), (port, found, pid)
    return pid


def stopped(run, module, pid, ports):
    import time
    until = time.monotonic() + 65
    while time.monotonic() < until:
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            if not (run / "server" / module / (module + ".pid")).exists() and not (
                    run / "server/pid" / (module + ".pid")).exists():
                for port in ports:
                    status = subprocess.run(["/usr/sbin/lsof", "-a", "-tiTCP:" + str(port), "-sTCP:LISTEN"],
                                            capture_output=True)
                    assert status.returncode == 1 and not status.stdout, port
                return
        time.sleep(.2)
    raise AssertionError(f"{module} PID {pid} or its registration remains")
