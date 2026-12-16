"""Exercise Kafka with disposable macOS profiles, private random loopback ports and a verified binary.

Set FLYENV_TEST_KAFKA_ROOT to the installation left by packages::tests::official_install_and_cached_reinstall.
The live test copies that installation. The separate empty-state fixture never runs a launcher.
"""
import socket
import tarfile
import time
from urllib.parse import quote
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import secrets
import shlex
import shutil
import struct
import subprocess
import sys
import tempfile

from native_window import live_window
from node_window import application_environment

ROOT = Path(__file__).resolve().parents[2]
KEY = "kafka"
VERSION = "0.1.5"
ARCHIVE = ROOT.parent / "FlyEnv/dist/plugins-release" / f"{KEY}-{VERSION}.flyenv-plugin"
REFERENCE = ROOT / "docs/v1/evidence/macos/original/kafka-plugin/shots/receipts.jsonl"
DIGEST = "6ff699f1a02fdc82f071252b6970162ea3bab864cd3d2e883570eb5045ccba15"
MANIFEST = ROOT / "crates/application/src/plugins/kafka.json"

KAFKA = "4.4.0"
PACKAGE_DIGEST = "5d46df16e8dbd228fed83c3e6fc4306916cf3d9156184a7fc2462e9ad9711a7d"
JAVA = Path("/Library/Java/JavaVirtualMachines/jdk-21-oracle-java-se.jdk/Contents/Home").resolve()
EDITOR = "kafka-config-editor"
LOOP = "127.0.0.1"
SETTLE = "await app.wait(380)\n"
DISMISS = 'if (app.shows("id:notice-close")) await app.press("id:notice-close")\n'

def profile(base, locale, theme, *, hide_java=False):
    home = base / "Kafka 数据"
    home.mkdir(mode=0o700)
    records = json.loads((ROOT / "docs/v1/INVENTORY.json").read_text())["entries"]
    visible = {r["id"].split(".", 1)[1]: False for r in records if r["id"].startswith("module.")}
    visible[KEY] = True
    (home / "module-visibility.json").write_text(json.dumps({"showItem": visible, "onboardingVersion": 1}))
    (home / "settings.json").write_text(json.dumps({
        "locale": locale, "theme": theme, "accent": "#409eff",
        "editorConfig": {"theme": "vs-dark", "fontSize": 16, "lineHeight": 2},
    }))
    assert sha256(ARCHIVE.read_bytes()).hexdigest() == DIGEST
    raw = subprocess.check_output(["/usr/bin/tar", "-xOf", ARCHIVE, f"{KEY}/plugin.json"],
                                  env={"LC_ALL": "C"})
    info = json.loads(raw)
    assert info == json.loads(MANIFEST.read_text())
    assert (info["id"], info["version"], info["apiVersion"]) == (KEY, VERSION, 1)
    assert info["module"]["typeFlag"] == KEY
    folder = home / "plugins" / KEY / VERSION
    for owner in ("render", "fork"):
        assert info["entry"][owner] == f"{owner}/index.mjs"
        (folder / owner).mkdir(parents=True)
        (folder / owner / "index.mjs").touch(mode=0o600)
    (folder / "plugin.json").write_bytes(raw)
    secret = secrets.token_hex(32)
    private = home / ".plugin-install-secret"
    private.write_text(secret)
    private.chmod(0o600)
    token = sha256(f"{secret}:{KEY}:{VERSION}:".encode() + raw).hexdigest()
    state = home / "plugins.json"
    state.write_text(json.dumps({"version": 2, "sources": [], "plugins": {KEY: {
        "activeVersion": VERSION, "installToken": token, "source": "official", "enabled": True,
    }}}))
    state.chmod(0o600)
    env = application_environment(base, base / "fnm", base / "nvm")
    for key in list(env):
        if key.startswith(("FLYENV_PLUGIN_", "FLYENV_MCP_", "FLYENV_AI_", "XDG_")) or key.lower() in (
                "http_proxy", "https_proxy", "all_proxy", "codex_home", "claude_config_dir"):
            del env[key]
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base), ZDOTDIR=str(base),
               FLYENV_PLUGIN_REGISTRY_URL="http://127.0.0.1:1/unused",
               NO_PROXY="127.0.0.1,localhost", no_proxy="127.0.0.1,localhost", TZ="Asia/Shanghai")

    env.update(LANG="en_US.UTF-8", LC_ALL="en_US.UTF-8")
    for name in ("JAVA_HOME", "KAFKA_OPTS", "KAFKA_HEAP_OPTS", "JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS",
                 "_JAVA_OPTIONS", "CLASSPATH", "JMX_PORT", "LOG_DIR", "SDKMAN_DIR"):
        env.pop(name, None)
    wrapper = base / "bin/nsh"
    wrapper.parent.mkdir()
    executable = shutil.which("nsh")
    assert executable
    policy = ('(version 1)(allow default)(deny network-outbound (remote ip "*:*"))'
              '(allow network-outbound (remote ip "localhost:*"))')
    if hide_java:
        policy += '(deny file-read* (regex #"/bin/java$"))'
    wrapper.write_text('#!/bin/sh\nexec /usr/bin/sandbox-exec -p ' + shlex.quote(policy)
                       + ' ' + shlex.quote(executable) + ' "$@"\n')
    wrapper.chmod(0o700)
    env.update(PATH=str(wrapper.parent) + os.pathsep + env["PATH"],
               CARGO_NET_OFFLINE="true", HTTP_PROXY="http://127.0.0.1:1", HTTPS_PROXY="http://127.0.0.1:1")
    assert shutil.which("nsh", path=env["PATH"]) == str(wrapper)
    return home, env


def wait(key):
    return f'await app.waitFor("id:{key}",{{timeout:60000}})\n'


def press(key):
    return wait(key) + f'await app.press("id:{key}")\n'


def absent(key):
    return f'await app.waitUntil(()=>!app.shows("id:{key}"))\n'


def displayed(text):
    return f'await app.waitUntil(()=>app.texts().join("").includes({json.dumps(text)}),{{timeout:10000}})\n'


def replace(text):
    return (f'await app.paste("id:{EDITOR}",{{text:" "}})\nawait app.keyboard.press("mod+a")\n'
            + f'await app.paste("id:{EDITOR}",{{text:{json.dumps(text)}}})\n')


def enabled(key, value=True):
    return (wait(key) + f'await app.waitUntil(()=>app.enabled("id:{key}")==={json.dumps(value)},'
            '{timeout:60000})\n')


def launcher(base, fixture):
    version = "4.0.0" if fixture else KAFKA
    package = base / "legacy/app/kafka" / version
    binary = package / "bin/kafka-server-start.sh"
    package.parent.mkdir(parents=True, exist_ok=True)
    if fixture:
        binary.parent.mkdir(parents=True)
        binary.write_text("#!/bin/sh\nexit 1\n")
        binary.chmod(0o700)
        (package / "libs").mkdir()
        (package / f"libs/kafka-clients-{version}.jar").touch()
        return binary

    # Clone the installed software as an independent external FlyEnv layout.
    # Its managed installation and receipt must remain untouched.
    root = Path(os.environ["FLYENV_TEST_KAFKA_ROOT"]).resolve(strict=True) / KEY
    original = root / "packages" / version
    receipt = json.loads((original / ".flyenv-install.json").read_bytes())
    archive = root / "cache" / f"kafka_2.13-{version}.tgz"
    assert receipt["sha256"] == PACKAGE_DIGEST
    with archive.open("rb") as stream:
        digest = sha256()
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
        assert digest.hexdigest() == PACKAGE_DIGEST
    subprocess.run(["/bin/cp", "-cR", original, package], check=True)
    files = set()
    for item in package.rglob("*"):
        assert not item.is_symlink()
        if item.is_file():
            files.add(item)
    with tarfile.open(archive, "r|gz") as tgz:
        for member in tgz:
            if member.isdir():
                continue
            assert member.isfile()
            target = package / Path(member.name).relative_to(f"kafka_2.13-{version}")
            files.remove(target)
            with tgz.extractfile(member) as src:
                assert src.read() == target.read_bytes(), target
    assert files == {package / ".flyenv-install.json"}
    assert os.access(binary, os.X_OK) and os.access(JAVA / "bin/java", os.X_OK)
    return binary


def owner(port):
    probe = subprocess.run(["/usr/sbin/lsof", "-nP", "-a", "-iTCP:" + str(port), "-sTCP:LISTEN", "-Fp"],
                           capture_output=True, text=True)
    assert probe.returncode in (0, 1) and not probe.stderr, probe.stderr
    return [int(line[1:]) for line in probe.stdout.splitlines() if line.startswith("p")]


def verify_broker(config, ports, running):
    deadline = time.monotonic() + (60 if running else 15)
    while time.monotonic() < deadline:
        listeners = [owner(port) for port in ports]
        if running and all(len(row) == 1 for row in listeners):
            assert listeners[0] == listeners[1]
            line = subprocess.check_output(["/bin/ps", "-ww", "-p", str(listeners[0][0]), "-o", "command="],
                                           env={"LC_ALL": "en_US.UTF-8"}, text=True)
            # ps on macOS may escape non-ASCII path components.
            assert str(config.parents[4]) in line and "kafka.Kafka" in line and "server.properties" in line, line[-320:]
            assert (config.parents[1] / "data/meta.properties").is_file()
            print("Verified KRaft metadata and both private listeners on Java PID", listeners[0][0], flush=True)
            return
        if not running and not any(listeners):
            return
        time.sleep(.2)
    raise AssertionError((ports, listeners, running))


def diagnostics(target):
    for path in [target / "logs/server.log", *target.glob("*-start-*.log")]:
        if not path.is_file():
            continue
        lines = path.read_text(errors="replace").splitlines()
        problems = [line for line in lines if "Exception" in line or "ERROR" in line or "WARN" in line]
        print(path.name, *[s[:350] for s in problems[:6] + lines[-5:]], sep="\n", flush=True)


def fixture_states(base, home, env, enter, shot):
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        step(enter + wait("tab-static") + press("tab-topics") + wait("kafka-topics-no-version")
             + enabled("kafka-topic-add", False) + DISMISS + shot("topics-no-version"))
    binary = launcher(base, True)
    cache = home / KEY / "cache"
    cache.mkdir(exist_ok=True)
    (cache / "apache-kafka-2.13.json").write_text(json.dumps([["4.0.0", True], ["3.9.0", False]]))
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        step(enter + press("tab-service") + wait("kafka-install-java-" + quote(str(binary), safe=""))
             + shot("java-missing") + press("tab-topics") + wait("kafka-topics-no-java")
             + enabled("kafka-topic-add", False) + shot("topics-no-java"))
        step(press("tab-versions") + wait("tab-static") + absent("tab-brew") + absent("tab-port")
             + displayed("3.9.0") + displayed("4.0.0") + shot("version-static"))
        step(press("tab-service") + press("kafka-install-java-" + quote(str(binary), safe=""))
             + wait("java-tabs") + absent("kafka-tabs") + absent("nav-java"))
    assert json.loads((home / "module-visibility.json").read_text())["showItem"]["java"] is False
    assert not (home / KEY / "flyenv-kafka-java-bindings.json").exists()


def enter_topic(name):
    return f'await app.paste("id:kafka-topic-name",{{text:{json.dumps(name)}}})\n'


def topics(step, shot):
    add, save = "kafka-topic-add", "kafka-topic-save"
    loading = "kafka-topics-loading"
    step(press("tab-topics") + wait(loading) + shot("topics-loading") + enabled(add)
         + wait("kafka-topics-empty") + shot("topics-empty"))
    for name in ("billing.events", "events-archive", "orders"):
        step(press(add) + wait("kafka-topic-name") + enter_topic(name) + press(save)
             + wait("kafka-topic-" + name) + enabled(add) + DISMISS)
    step(shot("topics-list") + press(add) + wait("kafka-topic-create") + enabled("kafka-topic-minus", False)
         + shot("topic-create") + press(save) + wait("kafka-topic-error") + shot("topic-required")
         + press("kafka-topic-cancel") + absent("kafka-topic-create"))
    step(press(add) + wait("kafka-topic-name") + enter_topic("  order-items  ") + press("kafka-topic-plus")
         + 'expect(app.value("id:kafka-topic-partitions")).toBe("2")\n' + shot("topic-filled")
         + press(save) + wait("kafka-topic-order-items") + enabled(add) + DISMISS + shot("topic-created"))
    delete = "kafka-topic-delete-billing.events"
    step(press(delete) + wait("kafka-delete-confirm") + shot("topic-delete") + press("kafka-delete-cancel")
         + absent("kafka-delete-confirm") + wait(delete) + press(delete) + press("kafka-delete-ok")
         + wait(loading) + enabled(add) + absent(delete) + wait("kafka-topic-order-items") + DISMISS
         + shot("topic-deleted-refreshed"))
    step(press("kafka-topics-refresh") + wait(loading) + enabled(add) + absent(delete)
         + wait("kafka-topic-events-archive") + wait("kafka-topic-orders") + wait("kafka-topic-order-items"))


def loopback_java(base):
    # App Sandbox denies IPv4-mapped IPv6 under its localhost rule. Pass
    # the stack preference directly to the real system JDK for this test.
    # The supervisor intentionally strips inherited JVM options.
    java = base / "legacy/app/java-21"
    command = java / "bin/java"
    command.parent.mkdir(parents=True)
    command.write_text("#!/bin/sh\nexec " + shlex.quote(str(JAVA / "bin/java"))
                       + ' -Djava.net.preferIPv4Stack=true "$@"\n')
    command.chmod(0o700)
    return java


def live_states(base, home, env, enter, shot, binary, zh):
    java = loopback_java(base)
    suffix = quote(str(binary), safe="")
    start, stop = "service-start-" + suffix, "service-stop-" + suffix
    select = "kafka-java-" + suffix
    choice = "kafka-java-choice-" + quote(str(java), safe="")
    target = home / KEY / f"kafka-{KAFKA}"
    config = target / "config/server.properties"
    bindings = home / KEY / "flyenv-kafka-java-bindings.json"
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        step(enter + press("tab-service") + enabled(select) + enabled(start) + shot("service-stopped")
             + press(select) + wait(choice) + shot("java-menu") + press(choice) + enabled(select)
             + shot("java-selected"))
        assert json.loads(bindings.read_text())[str(binary)] == {"javaHome": str(java), "javaMajor": 21}
        step(press("tab-config") + wait(EDITOR) + displayed("node.id=1") + shot("config-source"))
        defaults = config.read_text()
        assert defaults == config.with_name("server-default.properties").read_text()
        assert r"Kafka \u6570\u636e" in defaults and "127.0.0.1:9092" in defaults
        step(press("tab-logs") + displayed("当前无日志" if zh else "No Logs")
             + enabled("log-clear", False) + shot("log-empty") + press("tab-service"))
        for kind, text in [("error", "ERROR Address already in use: 127.0.0.1:9092"),
                           ("out", "INFO KRaft controller starting")]:
            file = target / f"kafka-{KAFKA}-start-{kind}.log"
            file.write_text(text + "\n")
            step(press("tab-logs") + displayed(text) + shot("log-start-" + kind) + press("tab-service"))
            file.unlink()
        with socket.socket() as broker, socket.socket() as controller:
            for reserve in (broker, controller):
                reserve.bind((LOOP, 0))
            ports = [sock.getsockname()[1] for sock in (broker, controller)]
            assert ports[0] != ports[1]
            saved = defaults.replace(":9092", ":" + str(ports[0])).replace(":9093", ":" + str(ports[1]))
            step(press("tab-config") + wait(EDITOR) + replace(saved) + press("config-save")
                 + wait("notice-close") + press("notice-close") + press("tab-service"))
            assert config.read_text().strip() == saved.strip()
        print("Configured private loopback broker and controller", ports, flush=True)
        try:
            step(enabled(start) + press(start) + shot("service-busy") + enabled(stop)
                 + f'try {{ await app.press("id:{select}") }} catch {{}}\n'
                 + SETTLE + absent(choice) + DISMISS + shot("service-running"))
            verify_broker(config, ports, True)
            topics(step, shot)
            step(press("tab-logs") + wait("kafka-log") + enabled("log-refresh") + shot("log-service"))
            assert "Kafka" in (target / "logs/server.log").read_text()
            step(press("tab-service") + enabled(stop) + press(stop) + enabled(start) + enabled(select) + DISMISS)
            verify_broker(config, ports, False)
            step(press("tab-topics") + wait("notice-close")
                 + displayed("无法连接到 Kafka 服务" if zh else "Cannot connect to the Kafka broker")
                 + displayed(str(ports[0]))
                 + shot("topics-unavailable") + press("notice-close"))
        except Exception:
            diagnostics(target)
            raise
        finally:
            step(press("tab-service") + SETTLE + f'if(app.shows("id:{stop}")) {{\n'
                 + enabled(stop) + press(stop) + enabled(start) + '}\n')
    verify_broker(config, ports, False)
    assert (target / "data/meta.properties").is_file() and config.read_text().strip() == saved.strip()

def run(base, output, reference, fixture, seed_only):
    language, width, theme = (reference[key] for key in ("lang", "width", "theme"))
    zh = language == "zh"
    home, env = profile(base, "zh-CN" if zh else "en", theme, hide_java=fixture)
    enter = f"await app.setViewport({width},800)\n" + press("nav-kafka") + wait("kafka-tabs")
    states = {}

    def shot(name):
        assert name in reference["states"] and name not in states
        target = base / f"{language}-{width}-{theme}-kafka-plugin-{name}.png"
        states[name] = target
        pointer = 'await app.hover("id:tab-service")\n' if name.startswith(("service-", "config-", "log-")) else ""
        return pointer + SETTLE + (f"await app.screenshot({json.dumps(str(target))})\n" if output else "")

    if not fixture:
        binary = launcher(base, False)
    if seed_only:
        if fixture:
            launcher(base, True)
        print(language, "private profile and", "empty fixtures" if fixture else "official Kafka binary", "verified")
        return
    if fixture:
        fixture_states(base, home, env, enter, shot)
    else:
        live_states(base, home, env, enter, shot, binary, zh)
    excluded = {"topics-no-version", "topics-no-java", "java-missing", "version-static"}
    expected = excluded if fixture else set(reference["states"]) - excluded - {"topic-deleted-stale"}
    assert set(states) == expected, set(states) ^ expected
    if output:
        output.mkdir(parents=True, exist_ok=True)
        checksums = set()
        for path in states.values():
            if struct.unpack(">II", path.read_bytes()[16:24]) != (width, 800):
                subprocess.run(["/usr/bin/sips", "--resampleWidth", str(width), path], check=True,
                               stdout=subprocess.DEVNULL)
            png = path.read_bytes()
            assert struct.unpack(">II", png[16:24]) == (width, 800)
            digest = sha256(png).digest()
            assert digest not in checksums, path.name
            checksums.add(digest)
            shutil.copyfile(path, output / path.name)
    print(language, "fixture" if fixture else "live Kafka", len(states), "states verified", flush=True)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--language", choices=("en", "zh"))
    cli.add_argument("--screenshots-dir", type=Path)
    cli.add_argument("--seed-only", action="store_true")
    group = cli.add_mutually_exclusive_group()
    group.add_argument("--fixtures-only", action="store_true")
    group.add_argument("--live-only", action="store_true")
    args = cli.parse_args()
    if sys.platform != "darwin" or not __debug__:
        cli.error("The macOS test requires Python assertions")
    for line in REFERENCE.read_text().splitlines():
        reference = json.loads(line)
        if args.language and args.language != reference["lang"]:
            continue
        for fixture in ([True] if args.fixtures_only else [False] if args.live_only else [True, False]):
            with tempfile.TemporaryDirectory(prefix="flyenv-kafka-") as tmp:
                run(Path(tmp).resolve(), args.screenshots_dir, reference, fixture, args.seed_only)
