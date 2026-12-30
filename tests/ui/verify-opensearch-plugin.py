"""OpenSearch macOS reference states with a private fixture and no installed service.

The launcher has no listener. Dashboards fails its HTTPS preflight before
package resolution. Never install a certificate, launch Finder or open a URL.
"""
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

from migration_probes import top_error
from file_toolbar import file_toolbar
from native_window import live_window
from panel_button import panel_button
from node_window import application_environment
from search_window import file_tooltips, show_search_navigation

ROOT = Path(__file__).resolve().parents[2]
REFERENCE = ROOT / "docs/v1/evidence/macos/original/opensearch-plugin/shots/receipts.jsonl"
KEY = "opensearch"
VERSION = "0.1.1"
DIGEST = "55530ebe6967a2b15fab50d15d7cfb3fa7afde76f461212c345d6eee370dbc45"
SETTLE = "await app.wait(380)\n"
DISMISS = ('for (let i = 0; i < 3 && app.shows("id:message-close"); i++) await app.press("id:message-close >> nth=0")\n'
           'if (app.shows("id:notice-close")) await app.press("id:notice-close")\n')


def profile(base, key, locale, theme, *, controlled_brew=False, alternate=False, duplicates=False, policy_output=None):
    version, digest = VERSION, DIGEST
    archive = ROOT.parent / "FlyEnv/dist/plugins-release" / f"{key}-{version}.flyenv-plugin"
    manifest = ROOT / f"crates/application/src/plugins/{key}.json"
    home = base / "data"
    home.mkdir(mode=0o700)
    show_search_navigation(home, key)
    (home / "settings.json").write_text(json.dumps({
        "locale": locale, "theme": theme, "accent": "#409eff",
        "editorConfig": {"theme": "vs-dark", "fontSize": 16, "lineHeight": 2},
    }))
    assert sha256(archive.read_bytes()).hexdigest() == digest
    raw = subprocess.check_output(["/usr/bin/tar", "-xOf", archive, f"{key}/plugin.json"],
                                  env={"LC_ALL": "C"})
    info = json.loads(raw)
    assert info == json.loads(manifest.read_text())
    assert (info["id"], info["version"], info["apiVersion"]) == (key, version, 1)
    assert info["module"]["typeFlag"] == key
    folder = home / "plugins" / key / version
    for owner in ("render", "fork"):
        assert info["entry"][owner] == f"{owner}/index.mjs"
        (folder / owner).mkdir(parents=True)
        (folder / owner / "index.mjs").touch(mode=0o600)
    (folder / "plugin.json").write_bytes(raw)
    secret = secrets.token_hex(32)
    private = home / ".plugin-install-secret"
    private.write_text(secret)
    private.chmod(0o600)
    token = sha256(f"{secret}:{key}:{version}:".encode() + raw).hexdigest()
    state = home / "plugins.json"
    state.write_text(json.dumps({"version": 2, "sources": [], "plugins": {key: {
        "activeVersion": version, "installToken": token, "source": "official", "enabled": True,
    }}}))
    state.chmod(0o600)
    env = application_environment(base, base / "fnm", base / "nvm")
    allowed = {"USER", "LOGNAME", "SHELL", "TMPDIR", "PATH", "CARGO_HOME", "RUSTUP_HOME", "NSH_HOME",
               "NSH_CACHE", "FNM_DIR", "NVM_DIR", "FLYENV_DATA_ROOT", "SDKROOT", "DEVELOPER_DIR",
               "RUSTUP_TOOLCHAIN", "CARGO_TARGET_DIR", "CARGO_PROFILE_DEV_DEBUG", "CARGO_INCREMENTAL",
               "CARGO_BUILD_JOBS"}
    env = {name: value for name, value in env.items() if name in allowed}
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base), ZDOTDIR=str(base),
               FLYENV_PLUGIN_REGISTRY_URL="http://127.0.0.1:1/unused",
               NO_PROXY="127.0.0.1,localhost", no_proxy="127.0.0.1,localhost", TZ="Asia/Shanghai")

    env.update(LANG="en_US.UTF-8", LC_ALL="en_US.UTF-8")
    wrapper = base / "bin/nsh"
    wrapper.parent.mkdir()
    executable = shutil.which("nsh")
    assert executable
    policy = ('(version 1)(allow default)(deny network-outbound (remote ip "*:*"))'
              '(allow network-outbound (remote ip "localhost:*"))')
    # Hide both the Homebrew wrapper and its resolved installation. The only
    # launchable OpenSearch is the fixture under FLYENV_DATA_ROOT.
    for prefix in ("/opt/homebrew", "/usr/local", "/opt/local"):
        policy += f'(deny file-write* (subpath "{prefix}"))'
        policy += f'(deny file-read* process-exec (literal "{prefix}/bin/brew"))'
        for suffix in ("bin/opensearch", "Cellar/opensearch", "opt/opensearch", "etc/opensearch",
                       "var/log/opensearch", "Cellar/opensearch-dashboards"):
            policy += f'(deny file-read* process-exec (subpath "{prefix}/{suffix}"))'
    fixture = base / "legacy/app/opensearch/2.19.0/bin/opensearch"
    policy += '(deny file-read* process-exec (regex #"/brew$"))'
    if controlled_brew:
        brew = base / "controlled/brew"
        assert base.name.startswith("flyenv-search-brew-") and brew.resolve(strict=True) == brew
        assert brew.read_bytes() == (ROOT / "tests/fixtures/search-catalog/brew.py").read_bytes()
        policy += f'(allow file-read* process-exec (literal {json.dumps(str(brew))}))'
    policy += '(deny process-exec (regex #"/opensearch$"))'
    policy += f'(allow process-exec (literal {json.dumps(str(fixture))}))'
    if alternate:
        other = base / "legacy/app/opensearch/2.18.0/bin/opensearch"
        assert other.resolve(strict=True) == other and other.read_text() == fixture.read_text().replace("2.19.0", "2.18.0")
        policy += f'(allow process-exec (literal {json.dumps(str(other))}))'
    if duplicates:
        for letter in ("a", "b"):
            other = base / letter / "legacy/app/opensearch/2.19.0/bin/opensearch"
            assert other.resolve(strict=True) == other and other.read_bytes() == fixture.read_bytes()
            policy += f'(allow process-exec (literal {json.dumps(str(other))}))'
    assert subprocess.check_output(["/usr/bin/sandbox-exec", "-p", policy, fixture, "--version"],
                                   env={"HOME": str(base)}) == b"Version: 2.19.0\n"
    if policy_output:
        policy_output.write_text(policy)
    wrapper.write_text('#!/bin/sh\nexec /usr/bin/sandbox-exec -p ' + shlex.quote(policy)
                       + ' ' + shlex.quote(executable) + ' "$@"\n')
    wrapper.chmod(0o700)
    env.update(PATH=str(wrapper.parent) + os.pathsep + env["PATH"],
               CARGO_NET_OFFLINE="true", HTTP_PROXY="http://127.0.0.1:1", HTTPS_PROXY="http://127.0.0.1:1")
    assert shutil.which("nsh", path=env["PATH"]) == str(wrapper)
    return home, env


def wait(key):
    return f'await app.waitFor("id:{key}",{{timeout:12000}})\n'


def press(key):
    return wait(key) + f'await app.press("id:{key}")\n'


def absent(key):
    return f'await app.waitUntil(()=>!app.shows("id:{key}"))\n'


def displayed(text):
    return f'await app.waitUntil(()=>app.texts().join("").includes({json.dumps(text)}),{{timeout:10000}})\n'


def enabled(key, value=True):
    return (wait(key) + f'await app.waitUntil(()=>app.enabled("id:{key}")==={json.dumps(value)},'
            '{timeout:12000})\n')


def paste(key, value):
    return wait(key) + f'await app.paste("id:{key}",{{text:{json.dumps(value)}}})\n'


def value(key, content):
    return wait(key) + f'expect(app.value("id:{key}")).toBe({json.dumps(content)})\n'


STARTED = "[2026-12-16T09:00:00,000][INFO ][o.o.n.Node] [localhost] started"
HTTPS = "plugins.security.ssl.http.enabled: true"
YAML = f"cluster.name: local-search\nnode.name: localhost\npath.logs: logs\n{HTTPS}\n"


def authority(home):
    folder = home / "CA"
    folder.mkdir(mode=0o700)
    cert, key = (folder / f"FlyEnv-Root-CA.{suffix}" for suffix in ("crt", "key"))
    conf = folder / "test.cnf"
    conf.write_text("""[req]
distinguished_name=subject
prompt=no
x509_extensions=ca
[subject]
CN=Disposable OpenSearch test CA
[ca]
basicConstraints=critical,CA:true
keyUsage=critical,keyCertSign,cRLSign
subjectKeyIdentifier=hash
""")
    def openssl(*args):
        return subprocess.check_output(["/usr/bin/openssl", *args], cwd=folder,
                                       env={"HOME": str(home), "LC_ALL": "C"}, stderr=subprocess.PIPE)
    for ca in (cert, folder / "other.crt"):
        openssl("req", "-new", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "7",
                "-config", conf, "-keyout", ca.with_suffix(".key"), "-out", ca)
        matches = openssl("x509", "-in", ca, "-pubkey", "-noout") == openssl("rsa", "-in", key, "-pubout")
        assert matches == (ca == cert)
    (folder / "other.key").unlink()
    # Match the original renderer's tlsCAInvalid response using real input:
    # matching key, valid dates, no CA capability.
    conf.write_text(conf.read_text().replace("CA:true", "CA:false").replace("keyCertSign,cRLSign", "digitalSignature"))
    invalid = folder / "not-a-ca.crt"
    openssl("req", "-new", "-x509", "-key", key, "-days", "7", "-config", conf, "-out", invalid)
    assert b"CA:FALSE" in openssl("x509", "-in", invalid, "-text", "-noout")
    assert key.stat().st_mode & 0o077 == 0
    return cert, key


def seed(base, version="2.19.0", *, defer_stop=False, graceful_stop=False):
    assert version in ("2.19.0", "2.18.0")
    root = base / "legacy/app/opensearch" / version
    binary = root / "bin/opensearch"
    binary.parent.mkdir(parents=True)
    # Only the timeout probe needs a wrapper that consumes the first TERM
    # without exiting. The ordinary plugin UI still tests a single stop.
    handler = """
    $SIG{TERM} = sub {
        open(my $log, ">>", "signals") or die;
        print $log "$$\\n"; close $log;
        exit 0 if ++$stops == 2;
    };""" if defer_stop else ""
    if graceful_stop:
        # A plain Perl wrapper can exit and restart between two UI samples.
        # Model a JVM draining on its first TERM so the real in-flight state
        # can be observed, independently of the separate stop-timeout probe.
        assert not defer_stop
        handler = "    $SIG{TERM} = sub { select undef, undef, undef, 1; exit 0 };"
    # The process only supplies the observable wrapper contract. Verify its
    # start count independently of the UI for both restart-dialog decisions.
    binary.write_text("""#!/bin/sh
set -eu
if test "$1" = "--version"; then
    echo 'Version: 2.19.0'
    exit 0
fi
test "$1" = "-p"
test "$PWD" = "$OPENSEARCH_HOME"
test "$OPENSEARCH_PATH_CONF" = "$PWD/config"
exec /usr/bin/perl -e '
    STOP_HANDLER
    open(my $pid, ">", $ARGV[0]) or die;
    print $pid "$$\\n"; close $pid;
    open(my $record, ">>", "starts") or die;
    print $record "$$\\n"; close $record;
    $| = 1; print "[o.o.n.Node] [localhost] started\\n";
    sleep 180;
    sleep 180 if $stops == 1;
' "$2" org.opensearch.bootstrap.OpenSearch "-Dopensearch.path.home=$PWD" "-Dopensearch.path.conf=$PWD/config"
""".replace("2.19.0", version).replace("STOP_HANDLER", handler))
    binary.chmod(0o700)
    config = root / "config"
    config.mkdir()
    (config / "opensearch.yml").write_text(YAML)
    (config / "jvm.options").write_text("-Xms512m\n-Xmx512m\n")
    (config / "log4j2.properties").write_text("status = error\nrootLogger.level = info\n")
    log = root / "logs/local-search.log"
    log.parent.mkdir()
    log.write_text(STARTED + "\n")
    assert not (root / "starts").exists()
    return root


def restart(step, zh, accept, width):
    # AppKit alerts are intercepted by NSH. Their payload and disk/process
    # effects are testable, but screenshots of the alerts are unavailable.
    answer = ("立即重启" if zh else "Restart now") if accept else ("取消" if zh else "Cancel")
    tip = "重启 OpenSearch 服务后生效。" if zh else "Restart the OpenSearch service for the change to take effect."
    busy = enabled("switch-opensearch", False) + (
        'await app.waitUntil(()=>String(app.accessibility("id:switch-opensearch")?.checked)==="false")\n'
    ) if accept and width >= 960 else ""
    running = enabled("switch-opensearch") + (
        'await app.waitUntil(()=>String(app.accessibility("id:switch-opensearch")?.checked)==="true")\n'
    ) if width >= 960 else ""
    step(f'app.onDialog(()=>"{answer}")\n' + press("opensearch-dev-mode")
         + f'await app.waitUntil(()=>JSON.stringify(app.dialogs()).includes("{tip}"))\n'
         + busy + enabled("opensearch-dev-mode") + running + wait("message-success")
         + ('expect(app.count("id:message-warning")).toBe(1)\n' if accept else '')
         + 'await app.hover("id:sidebar-activity")\n'
         + 'await app.waitUntil(()=>app.count("id:message-close")===0,{timeout:9000})\n')


def common_bounds(width, zh):
    # Pinned Config.vue DOM boxes in original/opensearch-plugin/shots/layout.jsonl
    # and the 800/1480 captures. Only the widest dev description fits on one line.
    x = 101 if width <= 960 else 336
    y = 318.5 if width == 1480 else 334.5
    expected = {
        "dev-mode": [x, 185.75 if width == 1480 else 193.75, 40, 32],
        "tls": [x, y + 88, 132.797 if zh else 217.039, 32],
    }
    for field, label, offset in [("caCert", 127.930, 0), ("caKey", 133.031, 44)]:
        left = x + (91.234 if zh else label)
        right = width - 64 - 43.8125
        expected[field] = [left, y + offset, right - left, 32]
        expected["choose-" + field] = [right, y + offset, 43.8125, 32]
    # Compare each edge independently. Rounding the left and right edges
    # to half-points can move the resulting width by more than half a point.
    edges = {key: [x, y, x + w, y + h] for key, (x, y, w, h) in expected.items()}
    return f"""
for (const [key, dims] of Object.entries({json.dumps(edges)})) {{
  const box = app.layout("id:opensearch-"+key)!
  const actual = [box.x, box.y, box.x + box.width, box.y + box.height]
  console.log("opensearch control", key, actual.join(","))
  expect(actual.every((v,i)=>Math.abs(v-dims[i])<=0.5)).toBe(true)
}}
"""


def documents(step, shot, cert, key, zh, width):
    step(press("tab-config") + wait("opensearch-config-files") + wait("opensearch-config-0")
         + displayed("cluster.name: local-search") + wait("tab-common") + shot("config-yaml")
         + file_toolbar() + file_tooltips("opensearch", zh)
         + press("tab-jvm.options") + wait("opensearch-config-1") + displayed("-Xms512m")
         + absent("tab-common") + shot("config-jvm")
         + file_toolbar() + file_tooltips("opensearch", zh, common=False)
         + press("tab-log4j2.properties") + wait("opensearch-config-2") + displayed("rootLogger.level")
         + absent("tab-common") + shot("config-log4j")
         + file_toolbar() + file_tooltips("opensearch", zh, common=False)
         + press("tab-opensearch.yml") + displayed("cluster.name: local-search") + press("tab-common")
         + enabled("opensearch-dev-mode") + enabled("opensearch-tls")
         + enabled("opensearch-choose-caCert") + enabled("opensearch-choose-caKey")
         + value("opensearch-caCert", str(cert)) + value("opensearch-caKey", str(key))
         + absent("opensearch-tls-directory") + 'await app.hover("id:tab-config")\n'
         + common_bounds(width, zh) + shot("config-common"))


def tls(step, shot, config, cert, zh):
    source = config / "opensearch.yml"
    field = "opensearch-caCert"
    missing = "找不到 CA 证书或私钥文件。" if zh else "CA certificate or private key file not found."
    invalid = ("CA 证书与私钥不匹配、证书已过期或没有 CA 签发权限。 请选择 RSA CA 证书及配对的未加密私钥。" if zh else
               "The CA certificate/private key do not match, are expired, or are not a signing CA. "
               "Select an RSA CA certificate and its matching unencrypted private key.")

    def issue(path):
        return (paste(field, " ") + 'await app.keyboard.press("mod+a")\n' + paste(field, str(path))
                + value(field, str(path)) + enabled("opensearch-tls") + press("opensearch-tls")
                + wait("message-close"))

    step(paste(field, " ") + 'await app.keyboard.press("mod+a")\nawait app.keyboard.press("backspace")\n'
         + enabled("opensearch-tls", False) + shot("tls-incomplete"))
    for name, error in (("missing.crt", missing), ("not-a-ca.crt", invalid), ("other.crt", invalid)):
        step(issue(cert.with_name(name)) + absent("opensearch-tls-directory") + top_error(error)
             + (shot("tls-rejected") if name == "other.crt" else "") + DISMISS + absent("message-close"))
        assert source.read_text() == YAML and not list(config.glob("*.bak")) and not (config / "flyenv-tls").exists()
    step(issue(cert)
         + enabled("opensearch-tls-directory") + shot("tls-success")
         + DISMISS
         # Mirror captures.cjs scrollIntoView({block:"end"}) without scrolling
         # the button another 8pt into the bottom padding on a short window.
         + 'const initial=app.layout("id:opensearch-tls-directory")!, body=app.layout("id:opensearch-common")!\n'
         + 'const distance=initial.y+initial.height-(body.y+body.height)\n'
         + 'if (distance>0) await app.scroll("id:opensearch-common",distance)\nawait app.wait(380)\n'
         + 'const button=app.layout("id:opensearch-tls-directory")!\n'
         + 'console.log("tls result",initial.y,distance,button.y,button.height,body.y,body.height)\n'
         + 'expect(button.y>=body.y && button.y+button.height<=body.y+body.height+1).toBe(true)\n'
         + 'if (distance>0) expect(Math.abs(button.y+button.height-body.y-body.height)<=1).toBe(true)\n'
         + shot("tls-result") + press("tab-code") + wait("opensearch-config-0")
         + displayed("flyenv-tls/") + shot("config-updated"))
    backup, = config.glob("opensearch.yml.flyenv-*.bak")
    assert backup.read_text() == YAML
    directory, = (config / "flyenv-tls").iterdir()
    assert str(directory.relative_to(config)) in source.read_text()
    assert {p.name for p in directory.iterdir()} == {
        "root-ca.pem", "node.pem", "node-key.pem", "admin.pem", "admin-key.pem"}
    assert (directory / "node-key.pem").read_bytes() != (directory / "admin-key.pem").read_bytes()
    for name in ("node", "admin"):
        assert (directory / f"{name}-key.pem").stat().st_mode & 0o077 == 0
        subprocess.run(["/usr/bin/openssl", "verify", "-CAfile", cert, directory / f"{name}.pem"],
                       check=True, env={"HOME": str(config)}, stdout=subprocess.DEVNULL)


def exercise(step, shot, ref, root, cert, key):
    zh = ref["lang"] == "zh"
    suffix = quote(str(root / "bin/opensearch"), safe="")
    start, stop = "service-start-" + suffix, "service-stop-" + suffix
    config = root / "config"
    source = config / "opensearch.yml"
    starts = root / "starts"
    step(f'await app.setViewport({ref["width"]},{600 if ref["width"] == 800 else 800})\n' + press("nav-opensearch") + wait("opensearch-tabs")
         + wait("tab-brew") + absent("tab-static") + press("tab-service") + enabled(start) + absent("opensearch-dashboard")
         + enabled("select-" + suffix, False)
         + shot("service-stopped"))
    # OpenSearch's version label is deliberately disabled. Verify the actual
    # selected bin persisted by scan before asking for any file or process.
    preferences = cert.parents[1] / "opensearch/preferences.json"
    assert json.loads(preferences.read_text())["selected"] == str(root / "bin/opensearch")
    if not zh:
        step(press("sidebar-fold") + 'await app.waitUntil(()=>app.layout("id:sidebar")?.width===45)\n'
             + press("sidebar-fold") + 'await app.waitUntil(()=>app.layout("id:sidebar")?.width===280)\n'
             + f'await app.hover("id:details-{suffix}")\n' + wait("command-alias-" + suffix)
             + wait("command-path-" + suffix) + absent("command-open-" + suffix)
             + press("command-alias-" + suffix) + wait("alias-list")
             + press("alias-add") + wait("alias-name") + press("alias-cancel") + press("alias-close"))
    documents(step, shot, cert, key, zh, ref["width"])
    step(press("tab-service") + enabled(start) + press(start) + absent("opensearch-dashboard")
         + 'await app.hover("id:tab-service")\n' + shot("service-busy", 0) + enabled(stop) + DISMISS + enabled("opensearch-dashboard")
         + panel_button("opensearch-dashboard") + shot("service-running"))
    first, = starts.read_text().splitlines()
    assert source.read_text() == YAML
    # Explicit HTTPS rejection is distinct from the Electron dev-mode error.
    if not zh:
        step(press("opensearch-dashboard") + top_error(None, window_width=ref["width"])
             + 'await app.hover("id:message-error")\nawait app.wait(3200)\n'
             + 'expect(app.count("id:message-error")).toBe(1)\n' + press("message-close") + absent("message-error"))
    step(press("opensearch-dashboard") + top_error(None, window_width=ref["width"]) + enabled("opensearch-dashboard")
         + displayed("Dashboards 暂不支持启用 TLS 的 OpenSearch 集群。" if zh else
                     "TLS secured OpenSearch clusters are not supported by Dashboards yet.")
         + 'await app.hover("id:sidebar-activity")\n'
         + 'await app.waitUntil(()=>app.count("id:message-error")===0,{timeout:9000})\n'
         + press("tab-config") + wait("opensearch-dev-mode")
         + enabled("opensearch-tls", False) + enabled("opensearch-dev-mode") + shot("config-running"))
    restart(step, zh, False, ref["width"])
    assert starts.read_text().splitlines() == [first]
    assert source.read_text() == YAML.replace(HTTPS, "# flyenv-dev-mode: " + HTTPS) + "plugins.security.disabled: true\n"
    restart(step, zh, True, ref["width"])
    assert source.read_text() == YAML
    prior, second = starts.read_text().splitlines()
    assert prior == first and second != first
    step(press("tab-service") + enabled(stop) + press(stop) + enabled(start) + absent("opensearch-dashboard")
         + DISMISS + press("tab-config") + enabled("opensearch-tls"))
    tls(step, shot, config, cert, zh)
    log = root / "logs/local-search.log"
    step(press("tab-logs") + wait("opensearch-log") + displayed("[localhost] started")
         + enabled("log-refresh") + shot("log-service") + file_toolbar(log=True) + file_tooltips("opensearch", zh, log=True))
    if not zh:
        with log.open("a") as writer:
            writer.write("search appended\n")
        step(displayed("search appended"))
        prior = log.with_suffix(".1")
        log.rename(prior)
        log.write_text("new generation\n")
        step(press("log-refresh") + displayed("new generation")
             + 'expect(app.texts().join("").includes("search appended")).toBe(false)\n'
             + 'app.onDialog(()=>"Cancel")\n' + press("log-clear") + 'await app.wait(500)\n')
        assert log.read_text() == "new generation\n"
        step('app.onDialog(()=>"Confirm")\n' + press("log-clear") + wait("message-close") + DISMISS)
        assert log.read_bytes() == b"" and "search appended" in prior.read_text()
        print("OpenSearch verified append, rotation, cancelled and confirmed clear", flush=True)
    step(press("tab-service"))
    log.unlink()
    step(press("tab-logs") + displayed("当前无日志" if zh else "No Logs") + enabled("log-clear", False)
         + shot("log-empty") + press("tab-versions") + wait("tab-brew")
         + absent("tab-port") + absent("tab-static")
         + wait("brew-missing") + enabled("brew-install")
         + displayed("如需安装 Homebrew, 可点击安装按钮进行安装" if zh else
                     "To install Homebrew, click the install button to proceed") + shot("initial-no-brew"))


def startup_error(base, output):
    """The launcher and the diagnostic collector must share one window error."""
    root = seed(base)
    # The sandbox self-test runs the unmodified fixture directly. Only the
    # application's version probe and service launch should leave receipts.
    home, env = profile(base, KEY, "zh-CN", "light")
    binary = root / "bin/opensearch"
    banner = binary.read_text().split("exec /usr/bin/perl", 1)[0]
    banner = banner.replace("    echo 'Version:", '    echo "$OPENSEARCH_TMPDIR" > "$0.probe"\n    echo \'Version:')
    binary.write_text(banner + """test "$TMPDIR" = "$OPENSEARCH_TMPDIR"
echo "$OPENSEARCH_TMPDIR" > "$0.launch"
echo 'warning: test JVM command' >&2
echo 'Error: test launch failure' >&2
echo 'Caused by: test classpath' >&2
exit 1
""")
    home = home.rename(base / "Application Support")
    previous = set()

    def retired(stage):
        path = Path(binary.with_suffix("." + stage).read_text().strip())
        assert path.name.startswith("flyenv-opensearch-") and " " not in str(path)
        assert not path.exists() and path not in previous
        previous.add(path)

    start = "service-start-" + quote(str(binary), safe="")
    no_footer = ('expect(app.texts().some(s=>s.startsWith("OpenSearch exited"))).toBe(false)\n'
                 'expect(app.count("id:notice-close")).toBe(0)\n')
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        step(press("nav-opensearch") + wait("opensearch-tabs") + press("tab-service") + enabled(start))
        retired("probe")
        for attempt, trigger in enumerate((start, "switch-opensearch")):
            step(press(trigger) + top_error("test launch failure", window_width=1200)
                 + 'expect(app.accessibility("id:message-error").label).toContain("OpenSearch exited")\n'
                 + enabled(start) + no_footer + 'await app.hover("id:message-error")\nawait app.wait(3200)\n'
                 + 'expect(app.count("id:message-error")).toBe(1)\n' + no_footer)
            if output:
                output.mkdir(exist_ok=True, parents=True)
                step('await app.screenshot(' + json.dumps(str((output / f"launch-error-{attempt}.png").resolve())) + ')\n')
            close = press("message-close") if not attempt else 'await app.hover("id:tab-service")\n'
            step(close + absent("message-error") + 'await app.wait(1200)\n' + no_footer
                 + absent("message-error") + enabled(start))
            retired("launch")
    print("PASS one top error per failed row/sidebar launch, hover, close, timeout and retry")


def desktop_defaults(base, output):
    """Exercise the actual desktop resolver inside a disposable macOS HOME."""
    root = seed(base)
    home, env = profile(base, "opensearch", "en", "light")
    desktop = base / "Library/Application Support/PhpWebStudy"
    desktop.parent.mkdir(parents=True)
    home.rename(desktop)
    server = base / "legacy/server"
    server.mkdir(parents=True, exist_ok=True)
    cert, key = authority(server)
    # These are intentional conflicts. The plugin prefers bin/opensearch
    # to a top-level command and the server CA to a user-data directory.
    shadow = root / "opensearch"
    shadow.write_text("#!/bin/sh\nexit 1\n")
    shadow.chmod(0o700)
    (desktop / "CA").mkdir()
    (desktop / "CA/FlyEnv-Root-CA.crt").write_text("unused")
    before = (cert.read_bytes(), key.read_bytes())
    suffix = quote(str(root / "bin/opensearch"), safe="")
    with live_window("App.tsx", desktop, env=env, startup_timeout=1200, private_profile=True) as step:
        step(press("nav-opensearch") + wait("tab-brew") + press("tab-service")
             + wait("service-version-" + suffix)
             + absent("service-version-" + quote(str(shadow), safe="")) + press("tab-config")
             + wait("opensearch-config-0") + press("tab-common")
             + value("opensearch-caCert", str(cert)) + value("opensearch-caKey", str(key)))
        if output:
            output.mkdir(exist_ok=True, parents=True)
            step('await app.screenshot(' + json.dumps(str(output / "desktop-ca.png")) + ')\n')
    assert before == (cert.read_bytes(), key.read_bytes()) and not (root / "starts").exists()
    print("Desktop server CA and preferred bin/opensearch verified")


def run(base, output, ref, seed_only):
    key, lang, theme, width = (ref[k] for k in ("flag", "lang", "theme", "width"))
    assert key == KEY and width in (800, 900, 1200, 1480)
    height = 600 if width == 800 else 800
    root = seed(base, graceful_stop=True)
    home, env = profile(base, key, "zh-CN" if lang == "zh" else "en", theme)
    cert, key_path = authority(home)
    if seed_only:
        print(lang, key, "isolated fixtures verified")
        return
    states = {}

    def shot(name, delay=380):
        assert name in ref["states"] and name not in states
        path = base / f"{lang}-{width}-{theme}-{key}-{name}.png"
        states[name] = path
        return (f'await app.wait({delay})\n' if delay else "") + (
            f'await app.screenshot({json.dumps(str(path))})\n' if output else "")

    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        exercise(step, shot, ref, root, cert, key_path)
    expected = {"service-stopped", "service-busy", "service-running", "config-yaml", "config-jvm",
                "config-log4j", "config-common", "config-running", "tls-incomplete", "tls-rejected",
                "tls-success", "tls-result", "config-updated", "log-service", "log-empty", "initial-no-brew"}
    assert set(states) == expected, set(states) ^ expected
    if output:
        output.mkdir(parents=True, exist_ok=True)
        digests = set()
        for path in states.values():
            if struct.unpack(">II", path.read_bytes()[16:24]) != (width, height):
                subprocess.run(["/usr/bin/sips", "--resampleWidth", str(width), path], check=True,
                               stdout=subprocess.DEVNULL)
            png = path.read_bytes()
            assert struct.unpack(">II", png[16:24]) == (width, height)
            digest = sha256(png).digest()
            assert digest not in digests, path.name
            digests.add(digest)
            shutil.copyfile(path, output / path.name)
    print(lang, key, len(states), "window states verified", flush=True)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--reference", type=Path, default=REFERENCE, help="Original receipts.jsonl")
    cli.add_argument("--language", choices=("en", "zh"))
    cli.add_argument("--screenshots-dir", type=Path)
    cli.add_argument("--seed-only", action="store_true")
    cli.add_argument("--desktop", action="store_true")
    cli.add_argument("--startup-error", action="store_true")
    args = cli.parse_args()
    if sys.platform != "darwin" or os.uname().machine != "arm64" or not __debug__:
        cli.error("The arm64 macOS test requires Python assertions")
    os.umask(0o077)
    if args.startup_error:
        with tempfile.TemporaryDirectory(prefix="flyenv-os-error-") as tmp:
            startup_error(Path(tmp).resolve(), args.screenshots_dir)
        raise SystemExit(0)
    if args.desktop:
        with tempfile.TemporaryDirectory(prefix="flyenv-profile-") as tmp:
            desktop_defaults(Path(tmp).resolve(), args.screenshots_dir and args.screenshots_dir.resolve())
        raise SystemExit(0)
    for line in args.reference.read_text().splitlines():
        ref = json.loads(line)
        if (args.language and args.language != ref["lang"]):
            continue
        with tempfile.TemporaryDirectory(prefix="flyenv-opensearch-") as tmp:
            run(Path(tmp).resolve(), args.screenshots_dir, ref, args.seed_only)
