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

from native_window import live_window
from node_window import application_environment

ROOT = Path(__file__).resolve().parents[2]
REFERENCE = ROOT / "docs/v1/evidence/macos/original/opensearch-plugin/shots/receipts.jsonl"
KEY = "opensearch"
VERSION = "0.1.1"
DIGEST = "55530ebe6967a2b15fab50d15d7cfb3fa7afde76f461212c345d6eee370dbc45"
SETTLE = "await app.wait(380)\n"
DISMISS = 'if (app.shows("id:notice-close")) await app.press("id:notice-close")\n'


def profile(base, key, locale, theme):
    version, digest = VERSION, DIGEST
    archive = ROOT.parent / "FlyEnv/dist/plugins-release" / f"{key}-{version}.flyenv-plugin"
    manifest = ROOT / f"crates/application/src/plugins/{key}.json"
    home = base / "data"
    home.mkdir(mode=0o700)
    records = json.loads((ROOT / "docs/v1/INVENTORY.json").read_text())["entries"]
    visible = {r["id"].split(".", 1)[1]: False for r in records if r["id"].startswith("module.")}
    visible[key] = True
    (home / "module-visibility.json").write_text(json.dumps({"showItem": visible, "onboardingVersion": 1}))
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
    policy += '(deny process-exec (regex #"/opensearch$"))'
    policy += f'(allow process-exec (literal {json.dumps(str(fixture))}))'
    assert subprocess.check_output(["/usr/bin/sandbox-exec", "-p", policy, fixture, "--version"],
                                   env={"HOME": str(base)}) == b"Version: 2.19.0\n"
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


def seed(base):
    root = base / "legacy/app/opensearch/2.19.0"
    binary = root / "bin/opensearch"
    binary.parent.mkdir(parents=True)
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
    open(my $pid, ">", $ARGV[0]) or die;
    print $pid "$$\\n"; close $pid;
    open(my $record, ">>", "starts") or die;
    print $record "$$\\n"; close $record;
    $| = 1; print "[o.o.n.Node] [localhost] started\\n";
    sleep 180;
' "$2" org.opensearch.bootstrap.OpenSearch "-Dopensearch.path.home=$PWD" "-Dopensearch.path.conf=$PWD/config"
""")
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


def restart(step, zh, accept):
    # AppKit alerts are intercepted by NSH. Their payload and disk/process
    # effects are testable, but screenshots of the alerts are unavailable.
    answer = ("立即重启" if zh else "Restart now") if accept else ("取消" if zh else "Cancel")
    tip = "重启 OpenSearch 服务后生效。" if zh else "Restart the OpenSearch service for the change to take effect."
    step(f'app.onDialog(()=>"{answer}")\n' + press("opensearch-dev-mode")
         + f'await app.waitUntil(()=>JSON.stringify(app.dialogs()).includes("{tip}"))\n'
         + enabled("opensearch-dev-mode") + SETTLE + DISMISS)


def documents(step, shot, cert, key):
    step(press("tab-config") + wait("opensearch-config-files") + wait("opensearch-config-0")
         + displayed("cluster.name: local-search") + wait("tab-common") + shot("config-yaml")
         + press("tab-jvm.options") + wait("opensearch-config-1") + displayed("-Xms512m")
         + absent("tab-common") + shot("config-jvm")
         + press("tab-log4j2.properties") + wait("opensearch-config-2") + displayed("rootLogger.level")
         + absent("tab-common") + shot("config-log4j")
         + press("tab-opensearch.yml") + displayed("cluster.name: local-search") + press("tab-common")
         + enabled("opensearch-dev-mode") + enabled("opensearch-tls")
         + enabled("opensearch-choose-caCert") + enabled("opensearch-choose-caKey")
         + value("opensearch-caCert", str(cert)) + value("opensearch-caKey", str(key))
         + absent("opensearch-tls-directory") + shot("config-common"))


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
                + wait("notice-close"))

    step(paste(field, " ") + 'await app.keyboard.press("mod+a")\nawait app.keyboard.press("backspace")\n'
         + enabled("opensearch-tls", False) + shot("tls-incomplete"))
    for name, error in (("missing.crt", missing), ("not-a-ca.crt", invalid), ("other.crt", invalid)):
        step(issue(cert.with_name(name)) + absent("opensearch-tls-directory") + displayed(error)
             + (shot("tls-rejected") if name == "other.crt" else "") + DISMISS + absent("notice-close"))
        assert source.read_text() == YAML and not list(config.glob("*.bak")) and not (config / "flyenv-tls").exists()
    step(issue(cert)
         + enabled("opensearch-tls-directory") + shot("tls-success")
         + DISMISS + shot("tls-result") + press("tab-code") + wait("opensearch-config-0")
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
    step(f'await app.setViewport({ref["width"]},800)\n' + press("nav-opensearch") + wait("opensearch-tabs")
         + press("tab-service") + enabled(start) + absent("opensearch-dashboard")
         + enabled("select-" + suffix, False)
         + shot("service-stopped"))
    # OpenSearch's version label is deliberately disabled. Verify the actual
    # selected bin persisted by scan before asking for any file or process.
    preferences = cert.parents[1] / "opensearch/preferences.json"
    assert json.loads(preferences.read_text())["selected"] == str(root / "bin/opensearch")
    documents(step, shot, cert, key)
    step(press("tab-service") + enabled(start) + press(start) + absent("opensearch-dashboard")
         + shot("service-busy", 0) + enabled(stop) + DISMISS + enabled("opensearch-dashboard")
         + shot("service-running"))
    first, = starts.read_text().splitlines()
    assert source.read_text() == YAML
    # Explicit HTTPS rejection is distinct from the Electron dev-mode error.
    step(press("opensearch-dashboard") + wait("notice-close") + enabled("opensearch-dashboard")
         + displayed("Dashboards 暂不支持启用 TLS 的 OpenSearch 集群。" if zh else
                     "TLS secured OpenSearch clusters are not supported by Dashboards yet.")
         + DISMISS + press("tab-config") + wait("opensearch-dev-mode")
         + enabled("opensearch-tls", False) + enabled("opensearch-dev-mode") + shot("config-running"))
    restart(step, zh, False)
    assert starts.read_text().splitlines() == [first]
    assert source.read_text() == YAML.replace(HTTPS, "# flyenv-dev-mode: " + HTTPS) + "plugins.security.disabled: true\n"
    restart(step, zh, True)
    assert source.read_text() == YAML
    prior, second = starts.read_text().splitlines()
    assert prior == first and second != first
    step(press("tab-service") + enabled(stop) + press(stop) + enabled(start) + absent("opensearch-dashboard")
         + DISMISS + press("tab-config") + enabled("opensearch-tls"))
    tls(step, shot, config, cert, zh)
    log = root / "logs/local-search.log"
    step(press("tab-logs") + wait("opensearch-log") + displayed("[localhost] started")
         + enabled("log-refresh") + shot("log-service") + press("tab-service"))
    log.unlink()
    step(press("tab-logs") + displayed("当前无日志" if zh else "No Logs") + enabled("log-clear", False)
         + shot("log-empty") + press("tab-versions") + wait("tab-brew")
         + absent("tab-port") + absent("tab-static")
         + wait("brew-missing") + enabled("brew-install")
         + displayed("如需安装 Homebrew, 可点击安装按钮进行安装" if zh else
                     "To install Homebrew, click the install button to proceed") + shot("initial-no-brew"))


def run(base, output, ref, seed_only):
    key, lang, theme, width = (ref[k] for k in ("flag", "lang", "theme", "width"))
    assert key == KEY and width in (900, 1200)
    root = seed(base)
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
            if struct.unpack(">II", path.read_bytes()[16:24]) != (width, 800):
                subprocess.run(["/usr/bin/sips", "--resampleWidth", str(width), path], check=True,
                               stdout=subprocess.DEVNULL)
            png = path.read_bytes()
            assert struct.unpack(">II", png[16:24]) == (width, 800)
            digest = sha256(png).digest()
            assert digest not in digests, path.name
            digests.add(digest)
            shutil.copyfile(path, output / path.name)
    print(lang, key, len(states), "window states verified", flush=True)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--language", choices=("en", "zh"))
    cli.add_argument("--screenshots-dir", type=Path)
    cli.add_argument("--seed-only", action="store_true")
    args = cli.parse_args()
    if sys.platform != "darwin" or os.uname().machine != "arm64" or not __debug__:
        cli.error("The arm64 macOS test requires Python assertions")
    os.umask(0o077)
    for line in REFERENCE.read_text().splitlines():
        ref = json.loads(line)
        if (args.language and args.language != ref["lang"]):
            continue
        with tempfile.TemporaryDirectory(prefix="flyenv-opensearch-") as tmp:
            run(Path(tmp).resolve(), args.screenshots_dir, ref, args.seed_only)
