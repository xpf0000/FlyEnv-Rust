"""Exercise real Http Serve folder and QR panels on a private extracted macOS app."""
import argparse
from contextlib import suppress
from hashlib import sha256
from http.client import HTTPConnection
import json
from pathlib import Path
import plistlib
import re
import select
import socket
from subprocess import PIPE, Popen, check_output, run
import sys
from tempfile import TemporaryDirectory

BUNDLE_ID = "com.flyenv.native.poc"
ADD = "tab-http-serve-add"
EMPTY = "http-serve-empty"
HERE = Path(__file__).resolve().parent


def http_body(port):
    connection = HTTPConnection("127.0.0.1", port, timeout=1)
    try:
        connection.request("GET", "/")
        response = connection.getresponse()
        return response.read() if response.status == 200 else None
    finally:
        connection.close()


def listener_ports(pid):
    listing = run(["/usr/sbin/lsof", "-nP", "-a", "-p", str(pid), "-iTCP", "-sTCP:LISTEN", "-Fn"],
                  capture_output=True, text=True, timeout=4)
    if listing.returncode == 1 and not listing.stdout:
        return set()
    listing.check_returncode()
    return {int(match.group(1)) for line in listing.stdout.splitlines()
            if (match := re.fullmatch(r"n(?:\*|127\.0\.0\.1|\[::\]):(\d+)", line))}


def stopped(port):
    with socket.socket() as probe:
        probe.settimeout(1)
        return probe.connect_ex(("127.0.0.1", port)) != 0


def verify(arguments, program, fixture):
    sys.path.insert(0, str(arguments.repo / "tests/ui"))
    from packaged_window import await_result, launch_workspace_app

    private_app = fixture / "app"
    for directory in (private_app, fixture / "user", fixture / "legacy"):
        directory.mkdir()
    # Put the route at a predictable location in the virtualized side list.
    module_ids = check_output(
        ["node", "--experimental-transform-types", "--input-type=module", "-e",
         'import {modules} from "./src/navigation.ts";console.log(JSON.stringify(modules.map(x=>x.id)))'],
        cwd=arguments.repo, text=True)
    visibility = dict.fromkeys(json.loads(module_ids), False)
    visibility["httpserver"] = True
    (private_app / "module-visibility.json").write_text(json.dumps(
        {"showItem": visibility, "onboardingVersion": 1}))
    (private_app / "settings.json").write_text(
        '{"locale":"en","theme":"light","accent":"#409eff"}')

    first = fixture / "FlyEnv-Positive-A ' 中文"
    second = fixture / "FlyEnv-Positive-B ' 路径"
    export = fixture / ("FlyEnv-QR-Export-" + fixture.name)
    bodies = [b"Http Serve packaged witness A", b"Http Serve packaged witness B"]
    for folder, body in zip((first, second), bodies):
        folder.mkdir()
        (folder / "index.html").write_bytes(body)
    export.mkdir()
    state = private_app / "httpserver/directories.json"
    if arguments.registered:
        state.parent.mkdir()
        (state.parent / "initialized").touch()
        state.write_text(json.dumps([str(second), str(first)]))

    def drive(action, control):
        run([arguments.helper, str(pid), BUNDLE_ID, action, str(control)], check=True, timeout=20)

    def save_state():
        return state.read_bytes() if state.exists() else None

    def hear(body, ignore):
        matches = []
        for port in listener_ports(pid) - ignore:
            with suppress(OSError):
                if http_body(port) == body:
                    matches.append(port)
        assert len(matches) <= 1
        return matches[0] if matches else None

    def get_port(body, baseline):
        port = None

        def ready():
            nonlocal port
            port = hear(body, baseline)
            return port is not None

        await_result(ready, "The real HTTP response for the chosen folder is absent")
        return port

    def select_folder(control, folder):
        drive("press", control)
        drive("choose-private-folder", folder)
        drive("wait-private-panel-closed", "closed")
        drive("enabled", ADD)

    def cancel_folder(control):
        previous = save_state()
        ports = listener_ports(pid)
        drive("press", control)
        drive("cancel-folder-panel", "Cancel")
        drive("wait-private-panel-closed", "closed")
        drive("enabled", ADD)
        if control == EMPTY:
            drive("enabled", EMPTY)
        assert save_state() == previous
        assert listener_ports(pid) == ports

    logs = {"pids": [], "qr": "skipped", "finder": "skipped"}
    qr_failure = None
    with launch_workspace_app(arguments.helper, program, fixture) as pid:
        logs["pids"].append(pid)
        drive("press", "nav-httpserver")
        if arguments.registered:
            drive("wait-label", first)
            drive("wait-label", second)
            baseline = listener_ports(pid)
            drive("press", "http-serve-start")
            drive("wait", "http-serve-stop")
            drive("press", "http-serve-start")
            first_port = get_port(bodies[0], baseline)
            second_port = get_port(bodies[1], baseline | {first_port})
        else:
            drive("wait", EMPTY)
            baseline = listener_ports(pid)
            cancel_folder(EMPTY)
            drive("wait", EMPTY)
            select_folder(EMPTY, first)
            drive("wait-label", first)
            await_result(lambda: state.is_file() and json.loads(state.read_bytes()) == [str(first)],
                         "The empty-state folder selection did not persist")
            first_port = get_port(bodies[0], baseline)
            cancel_folder(ADD)
            select_folder(ADD, second)
            drive("wait-label", second)
            await_result(lambda: json.loads(state.read_bytes()) == [str(second), str(first)],
                         "Top Add did not persist the second folder before the first")
            second_port = get_port(bodies[1], baseline | {first_port})
        assert http_body(first_port) == bodies[0]
        assert http_body(second_port) == bodies[1]
        entry = ("native Start from stored private paths" if arguments.registered
                 else "real AppKit directory choices from empty state and Add, two Cancels")
        print(f"PASS PID {pid} {entry}; independent HTTP {first_port}/{second_port}", flush=True)

        if arguments.qr:
            try:
                expected_url = f"http://localhost:{first_port}/"
                image = export / f"localhost-{first_port}.png"
                drive("open-private-localhost-qr", expected_url)
                drive("press", "url-qr-save")
                drive("show-private-qr-folder", image)
                drive("cancel-save-panel", "Cancel")
                assert list(export.iterdir()) == []
                print(f"PASS PID {pid} native QR Save panel Cancel", flush=True)
                if arguments.overwrite:
                    marker = b"Private existing file must survive Cancel in the overwrite alert."
                    image.write_bytes(marker)
                    drive("open-private-localhost-qr", expected_url)
                    drive("press", "url-qr-save")
                    drive("save-private-qr", image)
                    drive("cancel-private-qr-overwrite", image)
                    drive("cancel-save-panel", "Cancel")
                    assert image.read_bytes() == marker
                    print(f"PASS PID {pid} native overwrite Cancel preserved the original bytes", flush=True)

                drive("open-private-localhost-qr", expected_url)
                drive("press", "url-qr-save")
                with Popen([arguments.helper, str(pid), BUNDLE_ID, "watch-private-qr-finder", image],
                           stdout=PIPE, stderr=PIPE, text=True) as finder:
                    try:
                        descriptor = finder.stdout.fileno()
                        assert select.select([descriptor], [], [], 4)[0], "Finder witness did not start"
                        assert finder.stdout.readline().strip() == "Ready to observe Finder"
                        drive("save-private-qr", image)
                        if arguments.overwrite:
                            drive("replace-private-qr", image)
                        await_result(lambda: image.is_file() and image.read_bytes().startswith(b"\x89PNG\r\n\x1a\n"),
                                     "No PNG at the exact private destination")
                        png = image.read_bytes()
                        assert png[:8] == b"\x89PNG\r\n\x1a\n"
                        assert int.from_bytes(png[16:20], "big") == int.from_bytes(png[20:24], "big") == 300
                        witness = check_output([arguments.decoder, image], text=True, timeout=10).strip()
                        assert witness == expected_url
                        logs["qr"] = {"url": witness, "bytes": len(png), "sha256": sha256(png).hexdigest()}
                        print(f"PASS native QR PNG 300x300 {len(png)} bytes, Vision decoded {witness}", flush=True)
                        observation, error = finder.communicate(timeout=25)
                        print(observation.strip(), error.strip(), flush=True)
                        logs["finder"] = finder.returncode
                    finally:
                        if finder.poll() is None:
                            finder.terminate()
            except Exception as error:
                qr_failure = repr(error)
                logs["qr_error"] = qr_failure
                print(f"QR workflow incomplete: {qr_failure}", flush=True)

        drive("press-http-stop", first)
        await_result(lambda: stopped(first_port) != stopped(second_port),
                     "Stopping one folder must release exactly one private listener")
        closed_port, remaining_port, remaining_body = (
            (first_port, second_port, bodies[1]) if stopped(first_port)
            else (second_port, first_port, bodies[0]))
        assert http_body(remaining_port) == remaining_body
        assert listener_ports(pid) == baseline | {remaining_port}
        print(f"PASS PID {pid} stopped port {closed_port}; neighbor {remaining_port} still answers", flush=True)

    await_result(lambda: stopped(remaining_port), "The remaining listener survived process teardown")
    with launch_workspace_app(arguments.helper, program, fixture) as pid:
        logs["pids"].append(pid)
        drive("press", "nav-httpserver")
        drive("wait-label", first)
        drive("wait-label", second)
        drive("absent", "http-serve-stop")
        assert json.loads(state.read_bytes()) == [str(second), str(first)]
        print(f"PASS PID {pid} reopened both paths stopped; exact persisted folders unchanged", flush=True)
    assert [(folder / "index.html").read_bytes() for folder in (first, second)] == bodies
    print(json.dumps(logs), flush=True)
    if qr_failure or (arguments.qr and logs["finder"] != 0):
        raise RuntimeError(f"See recorded QR and Finder coverage: {logs}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--app", type=Path, required=True)
    parser.add_argument("--repo", type=Path, default=HERE / "worktree")
    parser.add_argument("--helper", type=Path, default=HERE / "http-serve-packaged-controls")
    parser.add_argument("--decoder", type=Path, default=HERE / "decode-qr")
    parser.add_argument("--qr", action="store_true")
    parser.add_argument("--registered", action="store_true")
    parser.add_argument("--overwrite", action="store_true")
    arguments = parser.parse_args()
    if arguments.overwrite and not arguments.qr:
        parser.error("--overwrite requires --qr")
    if sys.platform != "darwin" or check_output(["/usr/bin/uname", "-m"], text=True).strip() != "arm64":
        parser.error("Requires macOS arm64")
    bundle = arguments.app.resolve(strict=True)
    info = plistlib.loads((bundle / "Contents/Info.plist").read_bytes())
    assert info["CFBundleIdentifier"] == BUNDLE_ID
    run(["/usr/bin/codesign", "--verify", "--deep", "--strict", bundle], check=True, timeout=20)
    program = bundle / "Contents/MacOS" / info["CFBundleExecutable"]
    with TemporaryDirectory(prefix="flyenv-release-http-serve-", dir="/tmp") as directory:
        verify(arguments, program, Path(directory).resolve())


if __name__ == "__main__":
    main()
