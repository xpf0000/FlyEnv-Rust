"""Verify Neo4j's normal macOS AppKit workflow with private state and real Bolt/HTTP."""

import argparse
from base64 import b64encode
from datetime import datetime
import hashlib
import json
from pathlib import Path
import re
import runpy
import secrets
import socket
import subprocess
import sys
from tempfile import TemporaryDirectory
import time
from urllib.error import HTTPError
from urllib.parse import quote
from urllib.request import ProxyHandler, Request, build_opener

from native_window import live_window, root
from node_window import application_environment, show_node_navigation


ui = runpy.run_path(str(root / "tests/ui/verify-temporal.py"))
wait, press, label = (ui[name] for name in ("wait", "press", "label"))
capture, contains = (ui[name] for name in ("capture", "contains"))
selected, no_sources = (ui[name] for name in ("selected", "no_sources"))
wait_local, wait_stopped = (ui[name] for name in ("wait_local", "wait_stopped"))
upstream = runpy.run_path(str(root / "tests/ui/verify-neo4j-upstream.py"))
configure, listener, new_ports, run = (upstream[name] for name in ("configure", "listener", "new_ports", "run"))

VERSION = "5.26.35"
DIGEST = "974b2233bcfe9e7527dbe9aa2e4e5bb648f84156af55d8e986b946dcbb07822b"
RELEASES = ("2026.11.0", "2026.10.0", "2025.10.0", VERSION, "5.23.0")
APPEARANCES = (("en", "en", "light", 1200), ("zh", "zh-CN", "dark", 900))
STREAMS = ("start-out", "start-error", "neo4j.log", "debug.log")
ROW = f"poc-{VERSION}"
ENTER = press("nav-neo4j") + wait("neo4j-tabs")
QUERY = "MATCH (n:FlyEnvProbe) RETURN n.value AS value;"


def json_file(path, content):
    path.write_text(json.dumps(content))


def set_preferences(home, custom=()):
    cache = home / "neo4j/cache"
    cache.mkdir(parents=True)
    (cache.parent / "initialized").touch()
    arch = subprocess.check_output(["/usr/bin/uname", "-m"], text=True).strip()
    json_file(cache / f"versions-mac-{'arm64' if arch == 'arm64' else 'amd64'}.json", RELEASES)
    json_file(cache.parent / "preferences.json", {"selected": "", "notes": {}, "dirs": list(map(str, custom))})
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update(neo4j=True, java=True, node=False)
    json_file(visibility, settings)


def appearance(home, locale, theme):
    json_file(home / "settings.json", {"locale": locale, "theme": theme, "accent": "#409eff",
                                      "editorConfig": {"theme": "vs-dark", "fontSize": 16, "lineHeight": 2}})


def enabled(widget, value=True):
    selector = json.dumps("id:" + widget)
    return wait(widget) + f"await app.waitUntil(() => app.enabled({selector}) === {json.dumps(value)}, {{timeout:18000}})\n"


def absent(widget):
    return f'expect(!!app.accessibility("id:{widget}")).toBe(false)\n'


def table_columns(language):
    headings = (["Version", "Path", "Remark", "Java", "Env", "Alias", "Service", "Action"] if language == "en"
                else ["版本", "路径", "备注", "Java", "环境变量", "别名", "服务", "操作"])
    return ("const texts = app.texts()\nlet position = -1\n"
            f"for (const heading of {json.dumps(headings)}) {{\n"
            '  position = texts.indexOf(heading, position + 1)\n'
            '  if (position < 0) throw new Error(`Neo4j column missing or out of order: ${heading}`)\n}\n')


def grouped_file_tools():
    return """
const ids = ["config-reveal", "config-save", "config-default", "config-import",
             "config-export", "config-documentation"]
const buttons = ids.map(id => app.layout("id:" + id))
if (buttons.some(button => !button)) throw new Error(JSON.stringify(buttons))
const first = buttons[0]!
const horizontal = [0, 51, 102, 166, 217, 281]
for (const [index, button] of buttons.entries()) {
  expect(button!.width).toBe(52)
  expect(button!.height).toBe(32)
  expect(Math.abs(button!.y - first.y)).toBeLessThan(1)
  expect(Math.abs(button!.x - first.x - horizontal[index]!)).toBeLessThan(1)
}
expect(app.enabled("id:config-reveal")).toBe(false)
expect(app.enabled("id:config-documentation")).toBe(true)
"""


def verify_empty(home, env, shots):
    set_preferences(home)
    for language, locale, theme, width in APPEARANCES:
        appearance(home, locale, theme)
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
            shot = lambda name: capture(shots, f"{language}-neo4j-no-installation-{name}")
            steps(f"await app.setViewport({width},800)\n" + ENTER + wait("tab-static") + selected("versions")
                  + wait("copy-package-" + VERSION) + no_sources()
                  + 'await app.hover("id:tab-versions")\n' + shot("default"))
            steps(press("tab-service") + label("No Data" if language == "en" else "暂无数据")
                  + table_columns(language) + absent("neo4j-web") + shot("service"))
            steps(press("tab-config") + wait("neo4j-config-editor") + enabled("config-save", False)
                  + enabled("config-default", False) + grouped_file_tools() + shot("config"))
            steps(press("tab-logs") + wait("neo4j-log-editor") + absent("tab-neo4j.log")
                  + enabled("log-clear", False) + shot("log"))
        print(f"{language} Neo4j empty Static, service, configuration and logs at {width}×800.", flush=True)


def version_fixture(base, version):
    install = base / ("neo4j-" + version)
    (install / "lib").mkdir(parents=True)
    (install / "lib" / f"neo4j-{version}.jar").touch()
    binary = install / "bin/neo4j"
    binary.parent.mkdir()
    binary.write_text(f'#!/bin/sh\n[ "$1" = version ] || exit 64\nprintf "%s\\n" "neo4j {version}"\n')
    binary.chmod(0o700)
    return binary


def checked_java(home, major):
    home = home.resolve(strict=True)
    result = subprocess.run([home / "bin/java", "-version"], cwd=home, env={"PATH": "/usr/bin:/bin"},
                            capture_output=True, text=True, timeout=8, check=True)
    assert re.search(rf'\bversion "{major}(?:[."])', result.stdout + result.stderr), result.stderr
    return home


def setup_sdkman(base, env, jdks):
    sdkman = base / "isolated sdkman"
    candidates = sdkman / "candidates/java"
    candidates.mkdir(parents=True)
    for major, java in jdks.items():
        (candidates / f"jdk-{major}").symlink_to(java, target_is_directory=True)
    private_user = base / "private user"
    private_user.mkdir()
    env.update(HOME=str(private_user), SDKMAN_DIR=str(sdkman))


def install_release(steps, install, shots, online):
    source = "the official network" if online else "the verified archive cache"
    print(f"Installing Neo4j {VERSION} through Static using {source}.", flush=True)
    package = f"package-{VERSION}"
    steps(ENTER + press("tab-versions") + press(package))
    # NSH allows 30 seconds per attached test while installation is asynchronous.
    for _ in range(9):
        steps(f'const action = () => app.accessibility("id:{package}")?.label ?? ""\n'
              'const failed = () => action().startsWith("Retry ")\n'
              'try { await app.waitUntil(() => action().startsWith("Uninstall ") || failed(), {timeout:18000}) } catch {}\n'
              'if (failed()) {\nawait app.hover("text:Error")\nawait app.wait(800)\n'
              + capture(shots, "en-neo4j-install-error", settle=False)
              + 'throw new Error(app.texts().join(" | "))\n}\n')
        receipt = install / ".flyenv-install.json"
        if receipt.is_file():
            steps(f'await app.waitFor("label:Uninstall Neo4j-{VERSION}")\n'
                  + capture(shots, "en-neo4j-version-static-installed"))
            published = json.loads(receipt.read_text())
            assert published["sha256"] == DIGEST
            assert published["url"] == f"https://dist.neo4j.org/neo4j-community-{VERSION}-unix.tar.gz"
            return
    raise TimeoutError(f"Neo4j {VERSION} did not publish a managed installation.")


def binding(home, binary):
    path = home / "neo4j/java-bindings.json"
    data = json.loads(path.read_text())
    if str(binary) not in data:
        raise ValueError(f"Java selection is not yet recorded for {binary}")
    return data[str(binary)]


def requires_java(home, binary, major):
    def chosen():
        value = binding(home, binary)
        if value["javaMajor"] != major:
            raise ValueError(f"Java {major} selection has not been saved")
        return value

    return wait_local(f"Java {major} choice", chosen, timeout=10)


def java_details(steps, home, managed, fixture, jdks, language, shots):
    columns = table_columns(language)
    selector = "neo4j-java-" + quote(str(fixture), safe="")
    choice25 = "neo4j-java-choice-" + quote(str(jdks[25]), safe="")
    choice21 = "neo4j-java-choice-" + quote(str(jdks[21]), safe="")
    steps(ENTER + press("tab-service") + wait("service-start-" + ROW) + enabled(selector)
          + columns + label("Unsupported Neo4j version")
          + capture(shots, f"{language}-neo4j-service-stopped"))
    assert requires_java(home, managed, 21)["javaMajor"] == 21
    expected = 21 if language == "en" else 25
    assert requires_java(home, fixture, expected)["javaMajor"] == expected
    title25 = json.dumps(f"Java 25 · {jdks[25]}")
    title21 = json.dumps(f"Java 21 · {jdks[21]}")
    steps(press(selector) + wait(choice25) + wait(choice21)
          + 'const javaChoices = app.texts()\n'
          + f'expect(javaChoices.lastIndexOf({title25}) >= 0).toBe(true)\n'
          + f'expect(javaChoices.lastIndexOf({title25}) < javaChoices.lastIndexOf({title21})).toBe(true)\n'
          + capture(shots, f"{language}-neo4j-java-dropdown"))
    if language == "en":
        steps(press(choice25))
        assert requires_java(home, fixture, 25)["javaHome"] == str(jdks[25])
    else:
        steps('await app.keyboard.press("escape")\n')
    # The 5.26.35 release may see multiple installed Java 21 runtimes. Choose the supplied JDK explicitly.
    official = "neo4j-java-" + quote(str(managed), safe="")
    steps(press(official) + wait(choice21) + absent(choice25))
    if language == "en":
        steps(press(choice21))
        selected_java = requires_java(home, managed, 21)
        assert selected_java["javaHome"] == str(jdks[21])
    else:
        steps('await app.keyboard.press("escape")\n')
        assert binding(home, managed)["javaHome"] == str(jdks[21])
    return official


def reject_running_java_change(steps, widget, installed_java, screenshot, shots):
    selector = json.dumps("id:" + widget)
    choice = json.dumps("id:neo4j-java-choice-" + quote(str(installed_java), safe=""))
    steps(wait(widget) + f"try {{ await app.press({selector}) }} catch {{}}\n" + 'await app.wait(250)\n'
          + f"if (app.accessibility({choice})) {{\n"
          + capture(shots, screenshot, settle=False)
          + 'throw new Error("The Java selector opened during an active Neo4j service")\n}\n')


def save_config(steps, body):
    editor = '"id:neo4j-config-editor"'
    steps(f'await app.paste({editor},{{text:" "}})\n'
          'await app.keyboard.press("mod+a")\n'
          f'await app.paste({editor},{{text:{json.dumps(body)}}})\n'
          'await app.keyboard.press("mod+s")\n'
          + contains("Saved", 16000) + press("notice-close"))


def configure_instance(steps, base, instance, http, bolt, shots):
    config = instance / "conf/neo4j.conf"
    steps(press("tab-config") + wait("neo4j-config-editor") + enabled("config-default", False)
          + capture(shots, "en-neo4j-config-initial"))
    assert config.is_file() and not config.with_name("neo4j.conf.default").exists()
    initial = config.read_text()
    for name in ("data", "logs", "plugins"):
        assert f"server.directories.{name}={instance / name}" in initial, name
    assert "server.directories.import=import" in initial.splitlines()
    candidate = base / "private-neo4j.conf"
    configure(config, candidate, {
        "server.directories.run": str(instance / "run"),
        "server.directories.import": str(instance / "import"),
        "server.default_listen_address": "127.0.0.1",
        "server.http.listen_address": f"127.0.0.1:{http}",
        "server.http.advertised_address": f"127.0.0.1:{http}",
        "server.bolt.listen_address": f"127.0.0.1:{bolt}",
        "server.bolt.advertised_address": f"127.0.0.1:{bolt}",
        "server.https.enabled": "false",
        "dbms.security.auth_enabled": "true",
        "server.memory.heap.initial_size": "512m",
        "server.memory.heap.max_size": "512m",
        "server.memory.pagecache.size": "256m",
    })
    (instance / "run").mkdir(exist_ok=True)
    body = candidate.read_text()
    save_config(steps, body)
    assert config.read_text() == body
    # Stage only a private baseline so the real Restore Default action can be exercised.
    default = config.with_name("neo4j.conf.default")
    default.write_text(body)
    steps(press("tab-service") + press("tab-config") + enabled("config-default"))
    modified = body + "\n# FlyEnv AppKit private configuration edit\n"
    save_config(steps, modified)
    assert config.read_text() == modified
    steps(press("config-default") + enabled("config-save"))
    assert config.read_text() == modified
    steps(press("config-save") + contains("Saved", 16000) + press("notice-close")
          + capture(shots, "en-neo4j-config"))
    assert config.read_text() == body
    default.unlink()
    return body


def client_environment(base, install, instance, java):
    user = base / "bolt-client"
    user.mkdir(exist_ok=True)
    return {"HOME": str(user), "TMPDIR": str(user), "JAVA_HOME": str(java),
            "JAVA_TOOL_OPTIONS": f"-Duser.home={user}",
            "NEO4J_HOME": str(install), "NEO4J_CONF": str(instance / "conf"),
            "NEO4J_PID_FILE": str(instance / "run/neo4j.pid"),
            "PATH": f"{java}/bin:{install}/bin:/usr/bin:/bin:/usr/sbin:/sbin"}


def assert_owned(java, install, instance, ports):
    pids = {listener(port) for port in ports}
    if None in pids or len(pids) != 1:
        raise OSError("The expected private listeners must belong to one JVM")
    pid = pids.pop()
    command = subprocess.check_output(["/bin/ps", "-ww", "-p", str(pid), "-o", "command="], text=True, timeout=3)
    assert str(java / "bin/java") in command and str(install) in command and str(instance / "conf") in command
    listing = subprocess.check_output(
        ["/usr/sbin/lsof", "-anP", "-p", str(pid), "-iTCP", "-sTCP:LISTEN", "-Fn"], text=True, timeout=4)
    endpoints = {line[1:] for line in listing.splitlines() if line.startswith("n")}
    assert endpoints == {f"127.0.0.1:{port}" for port in ports}, endpoints
    return pid


def verify_bolt(install, client_env, password, bolt, create=False):
    cli = [install / "bin/cypher-shell", "-a", f"bolt://127.0.0.1:{bolt}", "--format", "plain"]
    env = {**client_env, "NEO4J_USERNAME": "neo4j", "NEO4J_PASSWORD": password}
    if create:
        run([*cli, "CREATE (:FlyEnvProbe {value: 52635});"], root=install, env=env)
    value, _ = run([*cli, QUERY], root=install, env=env)
    assert value.splitlines() == ["value", "52635"], value


def verify_protocol(install, instance, java, client_env, password, http, bolt, language):
    pid = wait_local("Neo4j Java listener ownership", lambda: assert_owned(java, install, instance, (http, bolt)))
    opener = build_opener(ProxyHandler({}))
    browser = f"http://127.0.0.1:{http}/"
    with opener.open(browser, timeout=5) as response:
        assert response.status == 200
    with opener.open(browser + "browser/", timeout=5) as response:
        assert response.status == 200 and b"<html" in response.read(1024 * 1024).lower()
    request = Request(browser + "db/neo4j/tx/commit", data=json.dumps({"statements": [{"statement": QUERY}]}).encode(),
                      headers={"Content-Type": "application/json"})
    try:
        with opener.open(request, timeout=5):
            raise AssertionError("The HTTP transaction accepted an unauthenticated query")
    except HTTPError as denied:
        assert denied.code == 401
    verify_bolt(install, client_env, password, bolt, create=language == "en")
    request.add_header("Authorization", "Basic " + b64encode(f"neo4j:{password}".encode()).decode())
    with opener.open(request, timeout=5) as response:
        actual = json.load(response)
        assert actual["errors"] == [] and actual["results"][0]["data"][0]["row"] == [52635]
    print(f"{language} owned JVM {pid}, private HTTP {http}, Bolt {bolt}, graph value 52635.", flush=True)
    return pid


def logs(steps, instance, language, shots):
    steps(press("tab-logs") + wait("neo4j-log-editor") + selected("neo4j.log"))
    for stream in STREAMS:
        steps(press("tab-" + stream) + selected(stream) + wait("neo4j-log-editor")
              + capture(shots, f"{language}-neo4j-log-{stream.removesuffix('.log')}"))
        filename = stream if stream.endswith(".log") else stream + ".log"
        path = instance / "logs" / filename
        assert path.is_file(), path
        if stream != "start-error":
            assert path.stat().st_size > 0, path


def shutdown_seconds(instance):
    started = None
    delays = []
    for line in (instance / "logs/neo4j.log").read_text().splitlines():
        if "shutdown initiated by request" in line or line.rstrip().endswith("Stopped."):
            stamp = datetime.strptime(line[:28], "%Y-%m-%d %H:%M:%S.%f%z")
            if "shutdown initiated by request" in line:
                started = stamp
            elif started is not None:
                delays.append((stamp - started).total_seconds())
                started = None
    assert delays, "Neo4j did not report a completed shutdown"
    return delays[-1]


def stop(steps, ports, pid, instance, language, shots, require_delay=True):
    steps(press("tab-service") + press("service-stop-" + ROW))
    def no_remaining_listener():
        if any(listener(port) for port in ports):
            raise OSError("The private Neo4j listeners are still active")

    wait_local("Graceful Neo4j shutdown", no_remaining_listener, timeout=120)
    wait_stopped(ports, [pid])
    seconds = shutdown_seconds(instance)
    if require_delay:
        assert seconds > 10, seconds
    steps(enabled("service-start-" + ROW) + absent("neo4j-web")
          + capture(shots, f"{language}-neo4j-service-shutdown"))
    print(f"{language} Neo4j logged a graceful shutdown in {seconds:.3f}s; released TCP {list(ports)}.", flush=True)


def verify_property_regression(steps, base, install, instance, body, client_env, password, java, http, bolt, shots):
    outside_pid = base / "outside-instance.pid"
    config = instance / "conf/neo4j.conf"
    foreign = body + f"internal.server.directories.pid_file : {outside_pid}\n"
    steps(press("tab-config") + wait("neo4j-config-editor"))
    save_config(steps, foreign)
    assert config.read_text() == foreign
    steps(press("tab-service") + press("service-start-" + ROW)
          + contains("Configure Neo4j PID storage under", 12000)
          + capture(shots, "en-neo4j-foreign-pid-rejected") + press("message-close"))
    assert not outside_pid.exists() and listener(http) is None and listener(bolt) is None

    bolt_only, http_count = re.subn(r"(?m)^server\.http\.enabled=true[ \t]*$", "server.http.enabled : false", body)
    bolt_only, run_count = re.subn(r"(?m)^server\.directories\.run=(.*)$", r"server.directories.run : \1", bolt_only)
    assert http_count == run_count == 1
    steps(press("tab-config") + wait("neo4j-config-editor"))
    save_config(steps, bolt_only)
    assert config.read_text() == bolt_only
    steps(press("tab-service") + press("service-start-" + ROW))
    pid = wait_local("Owned Bolt-only Neo4j JVM", lambda: assert_owned(java, install, instance, (bolt,)))
    verify_bolt(install, client_env, password, bolt)
    assert listener(http) is None and not outside_pid.exists()
    stop(steps, (bolt,), pid, instance, "en-properties", shots, require_delay=False)
    steps(press("tab-config") + wait("neo4j-config-editor"))
    save_config(steps, body)
    assert config.read_text() == body
    print("Java properties regression passed: foreign PID rejected, colon-disabled HTTP stayed closed, Bolt read the graph.",
          flush=True)


def uninstall(steps, install, instance, body, ports, pid, shots):
    store = instance / "data/databases/neo4j"
    records = [path for path in store.glob("*.db") if path.stat().st_size]
    assert records, store
    steps(press("tab-versions") + press("package-" + VERSION) + press("version-delete-force")
          + wait("version-delete-input") + 'await app.paste("id:version-delete-input",{text:"Force Delete"})\n'
          + capture(shots, "zh-neo4j-uninstall-running") + press("version-delete-confirm"))
    def removed():
        if install.exists():
            raise OSError("The managed release is still installed")

    wait_local("Managed uninstall", removed, timeout=90)
    wait_stopped(ports, [pid])
    steps(f'await app.waitFor("label:安装 Neo4j-{VERSION}")\n'
          + press("tab-service") + absent("service-start-" + ROW))
    assert (instance / "conf/neo4j.conf").read_text() == body
    assert all(file.is_file() and file.stat().st_size for file in records), records
    assert (instance / "logs/neo4j.log").is_file()
    print("Removed the running managed release; its private configuration, graph store and logs remain.", flush=True)


def verify_product(base, env, shots, archive, jdks, options):
    home = base / "installed"
    fixture = version_fixture(base / "version fixtures", "2025.10.0")
    unsupported = version_fixture(base / "version fixtures", "5.22.0")
    set_preferences(home, (fixture.parent.parent, unsupported.parent.parent))
    setup_sdkman(base, env, jdks)
    owner = home / "neo4j"
    install = owner / "packages" / f"neo4j-{VERSION}"
    binary = install / "bin/neo4j"
    key = hashlib.sha256(str(install).encode()).hexdigest()[:16]
    instance = owner / "instances" / key
    if not options.online_install:
        subprocess.run(["/bin/cp", "-c", archive, owner / "cache" / f"neo4j-{VERSION}.tar.gz"], check=True)
    http, bolt = new_ports()
    print(f"Private Neo4j Browser http://127.0.0.1:{http}/ and Bolt {bolt}.", flush=True)
    password = "Private-" + secrets.token_hex(12)
    client_env = client_environment(base, install, instance, jdks[21])
    old_pid = None
    for language, locale, theme, width in APPEARANCES:
        appearance(home, locale, theme)
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as steps:
            steps(f"await app.setViewport({width},800)\n")
            if language == "en":
                install_release(steps, install, shots, options.online_install)
                for name in ("bin/neo4j", "bin/neo4j-admin", "bin/cypher-shell", "LICENSE.txt"):
                    assert (install / name).is_file(), name
            java = java_details(steps, home, binary, fixture, jdks, language, shots)
            steps(press("tab-versions") + wait("tab-static") + no_sources()
                  + capture(shots, f"{language}-neo4j-version-static") + press("tab-service")
                  + press("select-" + ROW) + selected("service")
                  + 'await app.waitUntil(() => app.accessibility("id:select-' + ROW + '")?.selected === true)\n')
            if language == "en":
                body = configure_instance(steps, base, instance, http, bolt, shots)
                run([install / "bin/neo4j-admin", "dbms", "set-initial-password", password], root=install, env=client_env)
                with socket.socket() as occupant:
                    occupant.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
                    occupant.bind(("127.0.0.1", bolt))
                    occupant.listen()
                    steps(press("tab-service") + press("service-start-" + ROW)
                          + contains(f"Neo4j cannot use port {bolt}", 16000) + press("message-close"))
            else:
                assert (instance / "conf/neo4j.conf").read_text() == body
                steps(press("tab-config") + wait("neo4j-config-editor") + enabled("config-default", False)
                      + capture(shots, "zh-neo4j-config") + press("tab-service"))
            steps(press("service-start-" + ROW) + capture(shots, f"{language}-neo4j-service-starting", settle=False))
            reject_running_java_change(steps, java, jdks[21], f"{language}-neo4j-java-during-start-error", shots)
            pid = verify_protocol(install, instance, jdks[21], client_env, password, http, bolt, language)
            assert pid != old_pid
            old_pid = pid
            steps(wait("neo4j-web"))
            reject_running_java_change(steps, java, jdks[21], f"{language}-neo4j-java-during-run-error", shots)
            steps(capture(shots, f"{language}-neo4j-service-running")
                  + press("neo4j-web") + 'if (!app.enabled("id:neo4j-web")) {\n'
                  + capture(shots, f"{language}-neo4j-browser-opening", settle=False) + '}\n')
            logs(steps, instance, language, shots)
            if language == "en":
                stop(steps, (http, bolt), pid, instance, language, shots)
                if options.properties_regression:
                    verify_property_regression(
                        steps, base, install, instance, body, client_env, password, jdks[21], http, bolt, shots,
                    )
            else:
                uninstall(steps, install, instance, body, (http, bolt), pid, shots)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--archive", type=Path, help=f"verified official Neo4j {VERSION} archive for cache installation")
    parser.add_argument("--jdk", type=Path, help="home of an existing Java 21")
    parser.add_argument("--jdk25", type=Path, help="home of an existing Java 25")
    parser.add_argument("--online-install", action="store_true", help="download the selected release through Static")
    parser.add_argument("--properties-regression", action="store_true",
                        help="verify the private PID boundary and disable HTTP via Java properties")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--empty-only", action="store_true")
    modes.add_argument("--skip-empty", action="store_true")
    options = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("This test opens the real macOS AppKit application.")
    if options.empty_only and (options.properties_regression or options.online_install):
        parser.error("Properties and online-install checks require the installed workflow.")
    jdks = {}
    archive = None
    if not options.empty_only:
        if not options.jdk or not options.jdk25 or bool(options.archive) == options.online_install:
            parser.error("Supply both existing JDKs and one installation source, --archive or --online-install.")
        jdks = {21: checked_java(options.jdk, 21), 25: checked_java(options.jdk25, 25)}
        if options.archive:
            archive = options.archive.resolve(strict=True)
            with archive.open("rb") as stream:
                assert hashlib.file_digest(stream, "sha256").hexdigest() == DIGEST, archive
    shots = options.screenshots_dir.resolve()
    shots.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-neo4j-appkit-") as temporary:
        base = Path(temporary).resolve()
        env = application_environment(base, base / "fnm", base / "nvm")
        if not options.skip_empty:
            verify_empty(base / "empty", env, shots)
        if not options.empty_only:
            verify_product(base, env, shots, archive, jdks, options)
