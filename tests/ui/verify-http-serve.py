"""Exercise Http Serve through the normal macOS AppKit app with private sites."""

import argparse
import errno
from http.client import HTTPConnection
import json
import os
from pathlib import Path
import re
import socket
import subprocess
import sys
from tempfile import TemporaryDirectory, TemporaryFile
import time
from urllib.parse import quote, urlsplit


from native_window import live_window
from node_window import application_environment, show_node_navigation

DROP = "id:http-serve-drop"
PAGE = "id:http-serve-page"
EMPTY = "id:http-serve-empty"
TOOLBAR = "id:http-serve-toolbar"
ADD = "id:tab-http-serve-add"
CONFIRM = "id:http-serve-remove-confirm"
QR = "id:url-qr-image"
REPORT = "HTTP_SERVE_LOOPBACK_REPORT "
EN_EMPTY = "Click to upload files or drag to the blank space to upload files"
ZH_EMPTY = "点击上传文件 or 拖拽到空白处上传文件"
HOST = "127.0.0.1"
SHOTS = {
    (1200, 800): (280, (294, 20), (312, 78, 856, 120), (440.4, 183.3, 599.2, 491.4)),
    (960, 600): (280, (314, 20), (312, 78, 616, 120), (404.4, 153.3, 431.2, 351.4)),
    (800, 600): (45, (79, 20), (77, 78, 691, 120), (180.6, 153.3, 483.7, 351.4)),
}
CORS = ("Access-Control-Allow-Origin", "Access-Control-Allow-Headers", "Access-Control-Allow-Methods")


def js(value):
    return json.dumps(value, ensure_ascii=False)


def press(selector):
    return f"await app.press({js(selector)})\n"


def wait(selector, *, gone=False, timeout=20000):
    return f"await app.waitFor({js(selector)}, {{state:{js('gone' if gone else 'shown')}, timeout:{timeout}}})\n"


def screenshot(output, name):
    return f"await app.wait(250)\nawait app.screenshot({js(str(output / (name + '.png')))})\n"


def contains(text):
    return f"await app.waitUntil(() => app.texts().some(value => value.includes({js(text)})), {{timeout:8000}})\n"


def expected_count(selector, count):
    return f"await app.waitUntil(() => app.count({js(selector)}) === {count}, {{timeout:15000}})\n"


def card(path):
    # Match encodeURIComponent, including the characters that it leaves alone.
    return "id:http-serve-card-" + quote(str(path), safe="-_.!~*'()")


def control(path, name):
    return f"{card(path)} >> id:http-serve-{name}"


def configure(home, locale, theme):
    home.mkdir(exist_ok=True)
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    config = json.loads(visibility.read_text())
    config["showItem"].update({"httpserver": True, "node": False})
    visibility.write_text(json.dumps(config))
    (home / "settings.json").write_text(json.dumps({
        "locale": locale, "theme": theme, "accent": "#409eff",
        "editorConfig": {"theme": "vs-dark", "fontSize": 16, "lineHeight": 2},
    }))


ENTER = press("id:nav-httpserver") + wait(PAGE)
NO_URLS = 'expect(app.texts().filter(value => /^http:\\/\\/localhost:[0-9]+\\/$/.test(value))).toEqual([])\n'


def viewport(width, height):
    side, *_ = SHOTS[(width, height)]
    return f"""
{{
await app.setViewport({width}, {height})
if ({side} === 280 && app.layout("id:sidebar")?.width === 45)
  await app.press("id:sidebar-fold")
await app.waitUntil(() => Math.abs((app.layout("id:sidebar")?.width ?? 0) - {side}) < 1)
const viewport = app.window("main").state()?.contentBounds.size
if (viewport?.width !== {width} || viewport?.height !== {height})
  throw new Error("Unexpected window dimensions " + JSON.stringify(viewport))
}}
"""


def geometry(width, height, *, empty=False, first=None, second=None):
    _, add, first_rect, well = SHOTS[(width, height)]
    checks = [(TOOLBAR, [*add, None, 38], 1.5), (ADD, [add[0] + 5, 25, None, 28], 1.5)]
    if empty:
        checks.append(("id:http-serve-drop-well", well, 2.5))
    else:
        if not first:
            raise ValueError("The first directory is required for a running-card check")
        checks.append((card(first), first_rect, 1.5))
        if second:
            checks.append((card(second), [first_rect[0], first_rect[1] + 150, first_rect[2], first_rect[3]], 1.5))
        for name, gap in (("stop", 112), ("remove", 61)):
            x, y, card_width, _ = first_rect
            checks.append((control(first, name), [x + card_width - gap, y + 49.5, 21, 21], 2))
    return f"""
for (const [selector, expected, tolerance] of {js(checks)}) {{
  const view = app.layout(selector)
  if (!view || view.hidden) throw new Error("Missing layout " + selector)
  const actual = [view.x, view.y, view.width, view.height]
  if (actual.some((value, i) => expected[i] !== null && Math.abs(value - expected[i]) > tolerance))
    throw new Error("Unexpected Http Serve frame " + selector + " " + JSON.stringify({{actual,expected}}))
}}
"""


def row_order(*paths):
    return f"""
const expectedFolders = {js([str(path) for path in paths])}
const visibleFolders = app.texts().filter(text => expectedFolders.includes(text))
expect(visibleFolders).toEqual(expectedFolders)
"""


def drop(*paths):
    return f"await app.dropFiles({js(DROP)}, {js([path.as_uri() for path in paths])})\n"


def attach_output(step, source):
    with TemporaryFile(mode="w+b") as output:
        sys.stdout.flush()
        sys.stderr.flush()
        stdout, stderr = os.dup(1), os.dup(2)
        error = None
        try:
            os.dup2(output.fileno(), 1)
            os.dup2(output.fileno(), 2)
            try:
                step(source)
            except subprocess.CalledProcessError as cause:
                error = cause
        finally:
            os.dup2(stdout, 1)
            os.dup2(stderr, 2)
            os.close(stdout)
            os.close(stderr)
        output.seek(0)
        return output.read().decode(errors="replace"), error


def report(step):
    # Report only loopback endpoints the user can see. The attached runner
    # streams its script output, so this needs no app filesystem capability.
    src = r"""
const active = app.texts().filter(text => /^http:\/\/localhost:[0-9]+\/$/.test(text))
"""
    marker = js(REPORT)
    transcript, error = attach_output(step, src + f"console.log({marker} + JSON.stringify(active))\n")
    if error:
        print(transcript, flush=True)
        raise error
    parse = lambda output: re.findall(re.escape(REPORT) + r"(\[[^\r\n]*?\])", output)
    reports = parse(transcript)
    if not reports:
        # Some attach drivers show only failures; use a tagged read-only
        # report in that mode and accept only the exit carrying that report.
        transcript, error = attach_output(step, src + f"throw new Error({marker} + JSON.stringify(active))\n")
        reports = parse(transcript)
        assert error and reports, transcript
    distinct = set(reports)
    if len(distinct) != 1:
        raise AssertionError(f"Expected one unambiguous attach report, got {transcript}")
    values = json.loads(distinct.pop())
    assert len(values) == len(set(values)), values
    for value in values:
        assert re.fullmatch(r"http://localhost:[1-9][0-9]*/", value), value
    return values


def fetch(port, route, method="GET"):
    connection = HTTPConnection(HOST, port, timeout=2)
    try:
        connection.request(method, route, headers={"Connection": "close"})
        with connection.getresponse() as response:
            return response.status, dict(response.getheaders()), response.read()
    finally:
        connection.close()


def check_directory(url, body, exclusive, other):
    port = urlsplit(url).port
    assert port is not None and 0 < port < 65536
    status, headers, content = fetch(port, "/")
    assert status == 200 and content == body
    headers = {key.lower(): value for key, value in headers.items()}
    assert headers["content-type"].startswith("text/html"), headers
    assert all(headers[name.lower()] == "*" for name in CORS), headers
    status, head, content = fetch(port, "/", "HEAD")
    assert status == 200 and not content, (status, content)
    head = {key.lower(): value for key, value in head.items()}
    assert head["content-length"] == str(len(body)), head
    assert fetch(port, "/" + exclusive)[2] == body
    assert fetch(port, "/" + other)[0] == 404
    return port


def listener(port, home):
    output = subprocess.run(
        ["/usr/sbin/lsof", "-anP", f"-iTCP:{port}", "-sTCP:LISTEN", "-Fp"],
        capture_output=True, text=True, timeout=4, check=False,
    )
    result = {int(line[1:]) for line in output.stdout.splitlines() if line.startswith("p")}
    assert len(result) == 1, f"Expected one local listener on {port}, got {result}"
    pid = result.pop()
    # A FlyEnv process owns this socket only if it also holds the open
    # module lease in the test's private application root.
    owned_lock = home / "httpserver/instance.lock"
    lease = subprocess.run(["/usr/sbin/lsof", "-anP", "-p", str(pid), "-Fp", str(owned_lock)],
                           capture_output=True, text=True, timeout=4, check=False)
    assert f"p{pid}" in lease.stdout.splitlines(), f"Port {port} has no lease for {owned_lock}"
    return pid


def closed(*ports):
    deadline = time.monotonic() + 8
    for port in ports:
        while True:
            with socket.socket() as client:
                client.settimeout(0.5)
                state = client.connect_ex((HOST, port))
            if state == errno.ECONNREFUSED:
                break
            if time.monotonic() >= deadline:
                raise AssertionError(f"The removed or stopped private listener on {port} still has result {state}")
            time.sleep(0.05)


def check_preferences(home, *paths):
    stored = json.loads((home / "httpserver/directories.json").read_text())
    assert stored == [str(path) for path in paths], stored


def qr_scope(step, output, decoder, url):
    image = output / "1200-en-qr.png"
    label = "label:" + url
    step(f"""
await app.hover({js(TOOLBAR)})
await app.waitFor({js(QR)}, {{state:"gone", timeout:4000}})
const start = Date.now()
await app.hover({js(label)})
await app.waitFor({js(QR)}, {{timeout:9000}})
expect(Date.now() - start).toBeGreaterThan(800)
const preview = app.layout({js(QR)})
expect(preview?.width).toBe(240)
expect(preview?.height).toBe(240)
expect(preview?.hidden).toBe(false)
await app.hover("id:url-qr-save")
await app.wait(350)
expect(app.shows({js(QR)})).toBe(true)
await app.screenshot({js(str(image))})
await app.hover({js(TOOLBAR)})
await app.waitFor({js(QR)}, {{state:"gone", timeout:4000}})
""")
    decoded = subprocess.check_output([decoder, image], text=True, timeout=30).splitlines()
    assert decoded == [url], f"PNG captured from AppKit did not decode to {url}, got {decoded}"


def removal(step, path, *, confirm, output=None, photo="1200-en-remove-confirm"):
    step(press(control(path, "remove")) + wait(CONFIRM) + f"""
const dialog = app.layout({js(CONFIRM)})
expect(Math.abs((dialog?.width ?? 0) - 420)).toBeLessThan(2)
expect(Math.abs((dialog?.height ?? 0) - 129)).toBeLessThan(6)
""" + (screenshot(output, photo) if output else "")
         + press("id:http-serve-remove-" + ("accept" if confirm else "cancel")) + wait(CONFIRM, gone=True)
         + wait(card(path), gone=confirm))


def exit_app(step, label):
    step(f"app.onDialog(() => {js(label)})\n" + press("id:sidebar-exit"), expect_exit=True)


def verify(base, output, *, startup_timeout):
    home = base / "app"
    configure(home, "en", "light")
    private = base / "fixtures"
    private.mkdir()
    first = private / "First 公共示例 - width and drag folder with a longer name"
    second = private / "Second 示例"
    while_away = private / "One new share just before leaving"
    ordinary = private / "not a directory.txt"
    ordinary.write_bytes(b"AppKit Http Serve fixture file, ignored by drag")
    sites = [
        ("first-only.txt", b"<p>AppKit Http Serve fixture one</p>\n"),
        ("second-only.txt", b"<p>AppKit Http Serve fixture two</p>\n"),
    ]
    for path, (unique, body) in zip((first, second), sites):
        path.mkdir()
        (path / "index.html").write_bytes(body)
        (path / unique).write_bytes(body)
    first, second = first.resolve(), second.resolve()
    while_away.mkdir()
    (while_away / "index.html").write_text("private third fixture")
    env = application_environment(base, base / "fnm", base / "nvm")
    decoder = base / "decode-http-serve-qr"
    subprocess.run(
        ["/usr/bin/swiftc", str(Path(__file__).with_name("http-serve-qr.swift")), "-o", str(decoder)],
        check=True, timeout=150,
    )
    with live_window("App.tsx", home, env=env, startup_timeout=startup_timeout) as step:
        step(viewport(1200, 800) + ENTER + wait(EMPTY) + contains(EN_EMPTY)
             + f'expect(app.accessibility({js(ADD)})?.selected).toBe(true)\n'
             + geometry(1200, 800, empty=True) + screenshot(output, "1200-en-empty"))
        step(viewport(800, 600) + geometry(800, 600, empty=True) + screenshot(output, "800-en-folded-empty"))
        step(viewport(960, 600) + geometry(960, 600, empty=True) + screenshot(output, "960-en-expanded-empty"))
        step(viewport(1200, 800) + drop(ordinary, first, first, second)
             + wait(control(first, "stop")) + wait(control(second, "stop")) + wait(EMPTY, gone=True)
             + row_order(first, second)
             + f"expect(app.texts()).not.toContain({js(str(ordinary))})\n"
             + geometry(1200, 800, first=first, second=second) + screenshot(output, "1200-en-running-two"))
        check_preferences(home, second, first)
        url_a, url_b = report(step)
        port_a = check_directory(url_a, sites[0][1], sites[0][0], sites[1][0])
        port_b = check_directory(url_b, sites[1][1], sites[1][0], sites[0][0])
        first_pid = listener(port_a, home)
        assert listener(port_b, home) == first_pid, "The two static servers have different owners"
        print(f"AppKit HTTP running: loopback ports {port_a}, {port_b}; common process {first_pid}", flush=True)
        qr_scope(step, output, decoder, url_a)
        step(viewport(800, 600) + geometry(800, 600, first=first, second=second)
             + screenshot(output, "800-en-folded-running")
             + viewport(960, 600)
             + geometry(960, 600, first=first, second=second)
             + screenshot(output, "960-en-expanded-running"))
        step(drop(second, ordinary, first, while_away) + press("id:nav-settings") + wait(PAGE, gone=True))
        assert fetch(port_a, "/")[2] == sites[0][1]
        assert fetch(port_b, "/")[2] == sites[1][1]
        step(ENTER + wait(control(while_away, "stop")) + row_order(first, second, while_away)
             + wait("label:" + url_a) + wait("label:" + url_b))
        existing_a, existing_b, third_url = report(step)
        assert (existing_a, existing_b) == (url_a, url_b)
        third_port = urlsplit(third_url).port
        assert fetch(third_port, "/")[2] == b"private third fixture"
        assert listener(third_port, home) == first_pid
        removal(step, while_away, confirm=True)
        closed(third_port)
        check_preferences(home, second, first)
        assert report(step) == [url_a, url_b], "Return to Http Serve changed the live port or order"
        step(viewport(1200, 800))
        removal(step, first, confirm=False, output=output)
        assert check_directory(url_a, sites[0][1], sites[0][0], sites[1][0]) == port_a
        check_preferences(home, second, first)
        step(press(control(first, "stop")) + wait(control(first, "start"))
             + wait("text:None") + wait("label:" + url_b) + screenshot(output, "1200-en-one-stopped"))
        closed(port_a)
        assert fetch(port_b, "/")[2] == sites[1][1] and listener(port_b, home) == first_pid
        step(press(control(first, "start")) + wait(control(first, "stop")) + row_order(first, second))
        restarted_a, unchanged_b = report(step)
        assert unchanged_b == url_b
        port_a = check_directory(restarted_a, sites[0][1], sites[0][0], sites[1][0])
        exit_app(step, "Confirm")
    closed(port_a, port_b)
    check_preferences(home, second, first)

    # Moving the private directory simulates a stale saved preference without
    # altering either site's data or replacing the application profile.
    displaced = private / "Temporarily moved fixture"
    second.rename(displaced)
    configure(home, "zh-CN", "dark")
    with live_window("App.tsx", home, env=env, startup_timeout=startup_timeout) as step:
        step(viewport(960, 600) + ENTER + wait(control(second, "start")) + wait(control(first, "start"))
             + row_order(second, first) + NO_URLS
             + 'expect(app.shows("text:无")).toBe(false)\n'
             + screenshot(output, "960-zh-restored-stopped"))
        step(press(control(second, "start")) + contains("Http Serve cannot open " + str(second))
             + wait(control(second, "start")) + NO_URLS
             + screenshot(output, "960-zh-missing-directory"))
        check_preferences(home, second, first)
        step(press("id:notice-close") + press(control(first, "start")) + wait(control(first, "stop")))
        url_a, = report(step)
        port_a = check_directory(url_a, sites[0][1], sites[0][0], sites[1][0])
        displaced.rename(second)
        step(press(control(second, "start")) + wait(control(second, "stop"))
             + row_order(second, first) + geometry(960, 600, first=second, second=first)
             + screenshot(output, "960-zh-expanded-running"))
        url_b, same_a = report(step)
        assert same_a == url_a
        port_b = check_directory(url_b, sites[1][1], sites[1][0], sites[0][0])
        assert listener(port_a, home) == listener(port_b, home)
        removal(step, second, confirm=True, output=output, photo="960-zh-remove-confirm")
        closed(port_b)
        assert fetch(port_a, "/")[2] == sites[0][1]
        assert (second / "index.html").read_bytes() == sites[1][1]
        check_preferences(home, first)
        removal(step, first, confirm=True)
        step(wait(EMPTY) + contains(ZH_EMPTY) + NO_URLS + screenshot(output, "960-zh-removed"))
        closed(port_a)
        check_preferences(home)
        assert (first / "index.html").read_bytes() == sites[0][1] and ordinary.is_file()
        exit_app(step, "确定")
    print("PASS: AppKit fixture drop, real HTTP, QR PNG decode, switch/reopen, stale path, stop, remove and shutdown", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--startup-timeout", type=int, default=1200)
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS")
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-http-serve-appkit-") as temp:
        verify(Path(temp).resolve(), output, startup_timeout=args.startup_timeout)


if __name__ == "__main__":
    main()
