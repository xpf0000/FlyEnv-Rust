"""Register, start, restart and reopen a real venv or Flutter SDK project from App.tsx."""
import argparse
import json
import os
from pathlib import Path
import runpy
import socket
import subprocess
import tempfile
import time
from urllib.parse import quote

from native_window import live_window
from node_window import application_environment, show_node_navigation


ui = runpy.run_path(str(Path(__file__).with_name("verify-go-projects.py")))
press, wait, text, field, run_state = (ui[k] for k in ("press", "wait", "text", "field", "run_state"))


PYTHON = """import json,os,socket,sys,time,private_dep
receipt = [os.getpid(),os.getcwd(),sys.prefix,os.environ['PROOF'],private_dep.value]
with socket.socket() as server:
    server.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    server.bind(('127.0.0.1',int(os.environ['PORT'])))
    server.listen()
    server.settimeout(90)
    until=time.monotonic()+120
    while time.monotonic()<until:
        with server.accept()[0] as conn:
            conn.sendall((json.dumps(receipt)+'\\n').encode())
"""

DART = r"""import 'dart:convert';
import 'dart:io';
import 'dart:async';
import 'private_dep.dart';
Future<void> main() async {
  final env = Platform.environment;
  final receipt = [pid, Directory.current.path, Platform.resolvedExecutable, env['PROOF'], value];
  final listener = await ServerSocket.bind(InternetAddress.loopbackIPv4, int.parse(env['PORT']!));
  Timer(const Duration(seconds: 120), () => exit(0));
  await for (final socket in listener) {
    socket.writeln(jsonEncode(receipt));
    await socket.close();
  }
}
"""


def setup_python(base, executable, root):
    env = application_environment(base, base / "fnm", base / "nvm")
    for key in ("VIRTUAL_ENV", "PYTHONPATH", "PYTHONHOME", "CONDA_PREFIX"):
        env.pop(key, None)
    env.update(HOME=str(base), ZDOTDIR=str(base), CFFIXED_USER_HOME=str(base), PYTHONNOUSERSITE="1")
    sdk = root / "private env"
    subprocess.run([executable, "-m", "venv", "--copies", "--without-pip", sdk], env=env, check=True)
    bin = (sdk / "bin/python3").resolve(strict=True)
    assert bin.is_relative_to(sdk)
    version, purelib = json.loads(subprocess.check_output([
        bin, "-c", "import json,platform,sysconfig;print(json.dumps([platform.python_version(),sysconfig.get_path('purelib')]))"
    ], env=env, text=True))
    site = Path(purelib).resolve(strict=True)
    assert site.is_relative_to(sdk)
    (site / "private_dep.py").write_text('value = "from-private-venv"\n')
    (root / "service.py").write_text(PYTHON)
    return env, sdk, bin, version, "exec python3 service.py", sdk, "from-private-venv"


def setup_flutter(base, source, root):
    sdk = base / "flutter"
    subprocess.run(["/bin/cp", "-cR", source, sdk], check=True)
    version = json.loads((sdk / "bin/cache/flutter.version.json").read_text())["frameworkVersion"]
    flutter = runpy.run_path(str(Path(__file__).with_name("verify-flutter.py")))
    env = flutter["isolated_environment"](base, sdk, base / "Library/Android/sdk")
    (root / "service.dart").write_text(DART)
    (root / "private_dep.dart").write_text('const value = "from-private-dart";\n')
    # Run the tool through the project alias, then the SDK's distinct Dart
    # launcher. A stale report must not satisfy a later start or restart.
    command = "flutter --version --machine > flutter.json && exec dart service.dart"
    return (env, sdk, sdk / "bin/flutter", version, command,
            sdk / "bin/cache/dart-sdk/bin/dart", "from-private-dart")


def receive(port):
    until = time.monotonic() + 40
    while time.monotonic() < until:
        try:
            with socket.create_connection(("127.0.0.1", port), timeout=1) as conn:
                with conn.makefile("rb") as response:
                    return json.loads(response.readline(16384))
        except (OSError, ValueError):
            time.sleep(.1)
    raise TimeoutError(f"Project not answering on {port}")


def retired(pid):
    until = time.monotonic() + 8
    while time.monotonic() < until:
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            return
        time.sleep(.05)
    raise AssertionError(f"Project worker {pid} is still alive")


def run(base, module, source, shots):
    home = base / "app"
    owner = home / module
    owner.mkdir(parents=True)
    folder = base / "Local project"
    folder.mkdir()
    env, sdk, bin, version, command, expected, dep = (setup_python if module == "python" else setup_flutter)(
        base, source, folder)
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    state = json.loads(visibility.read_text())
    state["showItem"].update({"node": False, module: True})
    visibility.write_text(json.dumps(state))
    (owner / "preferences.json").write_text(json.dumps(dict(dirs=[str(sdk)], selected="", notes={})))
    (owner / "initialized").touch()
    records = owner / "projects.json"
    assert not records.exists()
    with socket.socket() as lease:
        lease.bind(("127.0.0.1", 0))
        port = lease.getsockname()[1]

    def enter(step):
        step('await app.setViewport(1360,900)\n' + wait("nav-" + module) + press("nav-" + module)
             + wait("tab-projects") + press("tab-projects") + wait("project-add"))

    def start(step, key, marker, restart=False):
        (folder / "project.env").write_text(f"PORT={port}\nPROOF={marker}\n")
        if module == "flutter":
            (folder / "flutter.json").unlink(missing_ok=True)
        button = ("project-restart-" if restart else "project-run-") + key
        step(wait(button) + press(button) + run_state(key, "Stop"))
        try:
            reply = receive(port)
        except TimeoutError:
            print((owner / "project-logs" / f"{key}.err.log").read_text()[-800:], flush=True)
            raise
        assert Path(reply[1]).resolve() == folder and Path(reply[2]).resolve() == expected.resolve(), reply
        assert reply[3:] == [marker, dep], reply
        if module == "flutter":
            report = json.loads((folder / "flutter.json").read_text())
            origin = json.loads((sdk / "bin/cache/flutter.version.json").read_text())
            assert report["frameworkVersion"] == version
            assert report["frameworkRevision"] == origin["frameworkRevision"]
            if "flutterRoot" in report:
                assert Path(report["flutterRoot"]).resolve(strict=True) == sdk
        print(module, version, marker, "bound SDK, CWD, dependency and project environment confirmed", flush=True)
        return reply[0]

    def stop(step, key, pid):
        step(press("project-run-" + key) + run_state(key, "Start"))
        retired(pid)
        ui["closed"](port)

    with live_window("App.tsx", home, env=env, startup_timeout=900) as step:
        enter(step)
        option = version + "-" + str(bin)
        note = "Loopback " + module
        (folder / "project.env").write_text(f"PORT={port}\nPROOF=initial\n")
        step(press("tab-service") + wait("select-" + quote(str(bin), safe="")) + press("tab-projects"))
        step(press("project-add") + field("project-directory", str(folder)) + field("project-comment", note)
             + press("project-runtime") + text(option) + f'await app.press({json.dumps("text:" + option)})\n'
             + 'await app.wait(350)\n'
             + field("project-command", command)
             + f'expect(app.value("id:project-command")).toBe({json.dumps(command)})\n')
        step('await app.scroll("id:project-editor-fields",730)\n'
             + field("project-port", str(port)) + press("project-env-mode-file")
             + field("project-env-file", "project.env") + press("project-save") + 'await app.wait(1000)\n'
             + f'await app.screenshot({json.dumps(str(shots / (module + "-saved.png")))})\n')
        step(text(note))
        [project] = json.loads(records.read_text())
        assert project["binBin"] == str(bin) and project["binVersion"] == version
        key = project["id"]
        first = start(step, key, "initial")
        step(press("tab-service") + press("tab-projects") + run_state(key, "Stop"))
        assert receive(port)[0] == first
        second = start(step, key, "updated", True)
        retired(first)
        step(f'await app.screenshot({json.dumps(str(shots / (module + "-running.png")))})\n')
        stop(step, key, second)
    with live_window("App.tsx", home, env=env, startup_timeout=900) as step:
        enter(step)
        step(wait("project-row-" + key) + run_state(key, "Start"))
        assert json.loads(records.read_text()) == [project]
        stop(step, key, start(step, key, "reopen"))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    inputs = parser.add_mutually_exclusive_group(required=True)
    inputs.add_argument("--python", type=Path, help="Real interpreter with venv support")
    inputs.add_argument("--flutter", type=Path, help="Unpacked Flutter SDK root (APFS)")
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    args = parser.parse_args()
    args.screenshots_dir.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-project-app-", dir="/private/tmp") as tmp:
        run(Path(tmp).resolve(), "python" if args.python else "flutter",
            (args.python or args.flutter).resolve(strict=True), args.screenshots_dir.resolve())
