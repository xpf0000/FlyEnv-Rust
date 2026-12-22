"""Exercise macOS RustFS using the normal AppKit pages and official arm64 packages."""
import argparse
from datetime import datetime, timezone
from hashlib import file_digest, sha256
from hmac import digest
from http.client import HTTPConnection, HTTPException
import json
import os
from pathlib import Path
import runpy
from secrets import token_hex, token_urlsafe
import socket
import subprocess
import sys
from tempfile import TemporaryDirectory
import time


def source_root():
    for path in (Path.cwd(), *Path(__file__).resolve().parents):
        if (path / "tests/ui/native_window.py").is_file():
            return path
    raise RuntimeError("Run this probe from the FlyEnv-Rust repository.")


ROOT = source_root()
sys.path.insert(0, str(ROOT / "tests/ui"))

from native_window import live_window
from node_window import application_environment, show_node_navigation

zinc = runpy.run_path(str(ROOT / "tests/ui/verify-zincsearch.py"))
temporal = runpy.run_path(str(ROOT / "tests/ui/verify-temporal.py"))
enabled, absent, table_columns = (zinc[key] for key in ("enabled", "absent", "table_columns"))
press, wait, label = (temporal[key] for key in ("press", "wait", "label"))
capture, selected, no_sources = (temporal[key] for key in ("capture", "selected", "no_sources"))
contains, wait_local, wait_stopped = (temporal[key] for key in ("contains", "wait_local", "wait_stopped"))

APPEARANCES = (("en", "en", "light", 1200), ("zh", "zh-CN", "dark", 900))
RELEASES = {
    "1.1.0-preview.1": "4f216c440bf1524f89ca0383723cdef78a8dbbc27fc843941194abb45c6b68a0",
    "1.0.7": "4b8c7cf06c9b1c640bf48efdb92f0ab6857cac2836f591f3642c81d2d2f0813f",
}
HOST = "127.0.0.1"
ASSET = "rustfs-macos-aarch64-latest.zip"
ENTER = press("nav-rustfs") + wait("rustfs-tabs")
CODE = "rustfs-config-editor"
LOG = "rustfs-log-editor"
WEB = "rustfs-web"
DATA = "rustfs-data-dir"
EDIT = "rustfs-edit-dir"
FIELDS = {
    "Network": ("ADDRESS", "CONSOLE_ADDRESS", "SERVER_DOMAINS"),
    "Security": (
        "ACCESS_KEY", "ACCESS_KEY_FILE", "SECRET_KEY", "SECRET_KEY_FILE", "TLS_PATH",
        "KMS_ENABLE", "KMS_BACKEND", "KMS_KEY_DIR", "KMS_VAULT_ADDRESS", "KMS_VAULT_TOKEN",
        "KMS_DEFAULT_KEY_ID",
    ),
    "General": ("CONSOLE_ENABLE", "REGION", "LICENSE"),
    "Advanced": ("OBS_ENDPOINT",),
    "Performance": ("BUFFER_PROFILE_DISABLE", "BUFFER_PROFILE"),
}
NAVIGATION_HEADERS = {"Accept": "text/html,application/xhtml+xml,*/*;q=0.8", "User-Agent": "Mozilla/5.0",
                      "Sec-Fetch-Mode": "navigate", "Sec-Fetch-Dest": "document"}
PAYLOAD = b"RustFS macOS AppKit migration fixture\n"


def prepare(home):
    cache = home / "rustfs/cache"
    cache.mkdir(parents=True)
    (cache.parent / "initialized").touch()
    (cache / "versions-mac-arm64.json").write_text(json.dumps(tuple(RELEASES)))
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    settings = json.loads(visibility.read_text())
    settings["showItem"].update(rustfs=True, node=False)
    visibility.write_text(json.dumps(settings))
    return cache


def viewport(width):
    return f"await app.setViewport({width}, 800)\n"


def screenshot(output, language, state):
    return capture(output, f"{language}-rustfs-{state}")


def caption(id_, text):
    return f'await app.waitUntil(() => app.accessibility("id:{id_}")?.label === {json.dumps(str(text))})\n'


def config_page():
    return press("tab-config") + enabled("config-save") + absent("config-default") + grouped_file_tools()


def grouped_file_tools():
    return """
const ids = ["tab-code", "tab-common", "config-reveal", "config-save",
             "config-import", "config-export", "config-documentation"]
const buttons = ids.map(id => app.layout("id:" + id))
if (buttons.some(button => !button)) throw new Error(JSON.stringify(buttons))
const first = buttons[0]!
const horizontal = [0, 42, 96, 147, 211, 262, 326]
for (const [index, button] of buttons.entries()) {
  expect(button!.width).toBe(index < 2 ? 42 : 52)
  expect(button!.height).toBe(index < 2 ? 30 : 32)
  expect(Math.abs(button!.x - first.x - horizontal[index]!)).toBeLessThan(1)
}
"""


def edit_text(text):
    return (f'await app.paste("id:{CODE}", {{text:" "}})\n'
            'await app.keyboard.press("mod+a")\n'
            f'await app.paste("id:{CODE}", {{text:{json.dumps(text)}}})\n')


def save_notice(language):
    return (contains("Saved") if language == "en" else contains("已保存")) + press("notice-close")


def missing_logs(output, language):
    steps = ""
    for page, state in (("tab-logs", "log-missing"), ("tab-error-log", "error-log-missing")):
        steps += (press(page) + wait(LOG) + enabled("log-clear", False)
                  + screenshot(output, language, state))
    return steps


def common_structure():
    names = list(FIELDS)
    keys = ["RUSTFS_" + field for fields in FIELDS.values() for field in fields]
    return (
        'const groups = ' + json.dumps(names) + '\n'
        'const fields = ' + json.dumps(keys) + '\n'
        'for (const group of groups) expect(app.count("id:rustfs-group-" + group)).toBe(1)\n'
        'for (const field of fields) {\n'
        '  expect(app.count("id:rustfs-common-" + field)).toBe(1)\n'
        '  expect(app.count("role:checkbox[" + field + "]")).toBe(1)\n'
        '}\n'
    )


def verify_empty(home, env, output):
    prepare(home)
    for language, locale, theme, width in APPEARANCES:
        zinc["appearance"](home, locale, theme)
        empty = "No Data" if language == "en" else "暂无数据"
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(viewport(width) + ENTER + selected("versions") + wait("tab-static") + no_sources()
                 + wait("package-1.0.7") + screenshot(output, language, "empty-static"))
            step(press("tab-service") + label(empty) + table_columns(language) + absent(WEB)
                 + enabled(DATA, False) + enabled(EDIT, False) + screenshot(output, language, "empty-service"))
            step(config_page() + selected("code") + wait(CODE) + screenshot(output, language, "seed-config")
                 + press("tab-common") + wait("rustfs-common-RUSTFS_ADDRESS") + common_structure()
                 + enabled("rustfs-common-RUSTFS_ADDRESS", False) + screenshot(output, language, "empty-common")
                 + press("tab-code"))
            step(missing_logs(output, language))
        print(f"RustFS {language}: first visit Static, empty Service, blank Code, Common and both missing log pages", flush=True)
    assert (home / "rustfs/rustfs.conf").read_bytes() == b""
    assert not (home / "rustfs/rustfs.conf.default").exists()


def private_ports():
    with socket.socket() as api, socket.socket() as console:
        api.bind((HOST, 0))
        console.bind((HOST, 0))
        return api.getsockname()[1], console.getsockname()[1]


def sign(key, value):
    return digest(key, value.encode(), "sha256")


def s3(port, path="/", method="GET", body=b"", credentials=None, headers=None):
    authority = f"{HOST}:{port}"
    request_headers = {"Host": authority} | (headers or {})
    if credentials:
        user, secret = credentials
        now = datetime.now(timezone.utc)
        day, stamp = now.strftime("%Y%m%d"), now.strftime("%Y%m%dT%H%M%SZ")
        scope = f"{day}/us-east-1/s3/aws4_request"
        body_hash = sha256(body).hexdigest()
        names = "host;x-amz-content-sha256;x-amz-date"
        values = f"host:{authority}\nx-amz-content-sha256:{body_hash}\nx-amz-date:{stamp}\n"
        canonical = f"{method}\n{path}\n\n{values}\n{names}\n{body_hash}"
        signing_key = sign(sign(sign(sign(b"AWS4" + secret.encode(), day), "us-east-1"), "s3"), "aws4_request")
        signature = sign(signing_key, f"AWS4-HMAC-SHA256\n{stamp}\n{scope}\n{sha256(canonical.encode()).hexdigest()}")
        request_headers.update({
            "X-Amz-Date": stamp, "X-Amz-Content-Sha256": body_hash,
            "Authorization": f"AWS4-HMAC-SHA256 Credential={user}/{scope},SignedHeaders={names},Signature={signature.hex()}",
        })
    try:
        with_socket = HTTPConnection(HOST, port, timeout=3)
        try:
            with_socket.request(method, path, body=body if body or method == "PUT" else None, headers=request_headers)
            with with_socket.getresponse() as reply:
                return reply.status, reply.getheader("Location"), reply.read(1024**2)
        finally:
            with_socket.close()
    except HTTPException as error:
        raise OSError(str(error)) from error


def listen_owners(port):
    result = subprocess.run(
        ["/usr/sbin/lsof", "-anP", f"-iTCP:{port}", "-sTCP:LISTEN", "-Fp"],
        capture_output=True, text=True, timeout=3, check=False,
    )
    return {int(line[1:]) for line in result.stdout.splitlines() if line.startswith("p")}


def verify_running(binary, data, api, console, credentials):
    def check():
        owners = listen_owners(api)
        if len(owners) != 1:
            raise OSError(f"expected a single listener on {api}, found {owners}")
        pid = next(iter(owners))
        unicode_locale = dict(os.environ, LC_ALL="en_US.UTF-8")
        argv = subprocess.check_output(["/bin/ps", "-ww", "-p", str(pid), "-o", "command="],
                                        text=True, timeout=3, env=unicode_locale).strip()
        assert argv == f"{binary} server .", "RustFS command did not use its executable and cwd-relative volume"
        assert all(secret not in argv for secret in credentials), "RustFS argv exposes a credential"
        cwd = subprocess.check_output(["/usr/sbin/lsof", "-anP", "-p", str(pid), "-d", "cwd", "-Fn"],
                                       text=True, timeout=3, env=unicode_locale)
        assert f"n{data}" in cwd.splitlines(), "RustFS opened a different working directory"
        if console:
            assert listen_owners(console) == {pid}, "Console is not owned by the same RustFS process"
        if s3(api, "/health/ready")[0] != 200 or s3(api, credentials=credentials)[0] != 200:
            raise OSError("RustFS did not answer authenticated requests after readiness")
        return pid

    pid = wait_local("RustFS process identity and S3 readiness", check, timeout=50)
    if console:
        status, redirect, _ = s3(console, headers=NAVIGATION_HEADERS)
        assert (status, redirect) == (302, "/rustfs/console/")
        status, _, page = s3(console, redirect, headers=NAVIGATION_HEADERS)
        assert status == 200 and b"<html" in page.lower() and b"rustfs" in page.lower()
    assert s3(api)[0] == 403
    assert s3(api, credentials=(credentials[0], token_urlsafe(24)))[0] == 403
    return pid


def install(step, binary, version, output, *, online):
    action = "package-" + version
    step(press("tab-versions") + wait("tab-static") + no_sources() + enabled(action) + press(action))
    deadline = time.monotonic() + (1500 if online else 150)
    transferred = 0
    while time.monotonic() < deadline:
        step(f'const value = () => app.accessibility("id:{action}")?.label ?? ""\n'
             'const retry = () => value().startsWith("Retry ")\n'
             'try { await app.waitUntil(() => value().startsWith("Uninstall ") || retry(), {timeout:18000}) } catch {}\n'
             'if (retry()) {\n'
             + screenshot(output, "en", "install-error")
             + 'throw new Error("RustFS install failed: " + app.texts().join(" | "))\n}\n')
        receipt = binary.parent / ".flyenv-install.json"
        if binary.is_file() and receipt.is_file():
            verified = json.loads(receipt.read_text())
            assert verified["sha256"] == RELEASES[version]
            assert verified["url"] == f"https://github.com/rustfs/rustfs/releases/download/{version}/{ASSET}"
            assert "Mach-O 64-bit executable arm64" in subprocess.check_output(
                ["/usr/bin/file", "-b", binary], text=True, timeout=5)
            return
        if online:
            for partial in binary.parent.parent.glob(".transfer-*/download.zip"):
                if not partial.is_file():
                    continue
                try:
                    size = partial.stat().st_size
                except FileNotFoundError:
                    continue
                if size > transferred:
                    transferred = size
                    print(f"RustFS {version} fetched {size:,} bytes into the private stage", flush=True)
    raise TimeoutError(f"RustFS {version} was not published into its managed directory.")


def credential_file(path, text):
    with os.fdopen(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), "w") as output:
        output.write(text)


def release_workflow(base, env, output, version, archive):
    home = base / "测试 ' FlyEnv data"
    owner = home / "rustfs"
    cache = prepare(home)
    if archive:
        subprocess.run(["/bin/cp", "-c", archive, cache / f"rustfs-{version}.zip"], check=True)
    binary = owner / "packages" / f"rustfs-{version}" / "rustfs"
    data = owner / "data"
    if version.endswith("preview.1"):
        data = base / "独立 ' RustFS volume"
        data.mkdir(mode=0o700)
        # Supply known persisted data to the app. Native NSOpenPanel choice/cancel is a separate check.
        (owner / "storage.json").write_text(json.dumps({str(binary): str(data)}), encoding="utf-8")
    start, stop = f"service-start-poc-{version}", f"service-stop-poc-{version}"
    api, console = private_ports()
    credentials = ("fixture-" + token_hex(8), token_urlsafe(27))
    keys = base / "相对 ' test keys"
    keys.mkdir(mode=0o700)
    access = keys / "access key"
    secret = keys / "secret key"
    for path, value in zip((access, secret), credentials):
        credential_file(path, value)
    ignored = "# RUSTFS_ADDRESS=:9999\nFLYENV_MIGRATION_FIXTURE=left=right\n"
    conf = owner / "rustfs.conf"
    code = (f"{ignored}RUSTFS_ADDRESS = {HOST}:1\n"
            f"RUSTFS_CONSOLE_ADDRESS={HOST}:{console}\n"
            "RUSTFS_CONSOLE_ENABLE=true\n"
            f"RUSTFS_ACCESS_KEY_FILE={os.path.relpath(access, binary.parent)}\n"
            f"RUSTFS_SECRET_KEY_FILE={os.path.relpath(secret, binary.parent)}\n"
            "RUSTFS_REGION=us-east-1\n")
    saved = code.replace(f"{HOST}:1", f"{HOST}:{api}", 1)
    disabled = saved.replace("RUSTFS_CONSOLE_ENABLE=true", "RUSTFS_CONSOLE_ENABLE=false")
    bucket = "/flyenv-appkit-" + token_hex(6)
    key = bucket + "/persisted-object"
    print(f"RustFS {version}: {'official archive cache' if archive else 'cold official archive'}, "
          f"private API {api} and Console {console}", flush=True)

    for language, locale, theme, width in APPEARANCES:
        zinc["appearance"](home, locale, theme)
        shot = lambda state: screenshot(output, language, state)
        with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
            step(viewport(width) + ENTER)
            if language == "en":
                install(step, binary, version, output, online=archive is None)
                step(config_page() + selected("code") + wait(CODE) + edit_text(code)
                     + press("config-save") + save_notice(language) + shot("config-code"))
                assert conf.read_text() == code
                field = "id:rustfs-common-RUSTFS_ADDRESS"
                step(press("tab-common") + wait("rustfs-common-RUSTFS_ADDRESS") + common_structure()
                     + f'await app.clear("{field}")\n'
                     + f'await app.paste("{field}", {{text:"{HOST}:{api}"}})\n'
                     + press("config-save") + save_notice(language) + shot("config-common"))
                step('await app.scroll("id:rustfs-common-fields", 2400)\n'
                     + wait("rustfs-common-RUSTFS_BUFFER_PROFILE") + shot("config-common-advanced")
                     + 'await app.scroll("id:rustfs-common-fields", -2400)\n')
                assert conf.read_text() == saved, "Common did not preserve comments and unrelated equals"
                step(missing_logs(output, language))
            else:
                assert conf.read_text() == disabled
                step(config_page() + selected("common") + shot("config-common")
                     + press("tab-code") + wait(CODE) + edit_text(saved)
                     + press("config-save") + save_notice(language) + shot("config-code"))

            step(press("tab-versions") + wait("tab-static") + no_sources() + shot("static-installed")
                 + press("tab-service") + enabled(start) + table_columns(language)
                 + enabled(EDIT) + caption(DATA, data) + absent(WEB) + shot("service-stopped"))
            if language == "en":
                with socket.socket() as occupied:
                    occupied.bind((HOST, console))
                    occupied.listen()
                    step(press(start) + contains(f"RustFS cannot listen on {HOST}:{console}", 12000)
                         + absent(WEB) + shot("port-conflict") + press("message-close") + enabled(start))
                    assert not listen_owners(api), "A failed Console preflight left a RustFS API listener"
            step(press(start) + enabled(stop) + enabled(WEB) + shot("service-running"))
            pid = verify_running(binary, data, api, console, credentials)
            step(f'await app.hover("id:{WEB}")\n' + shot("console-tooltip") + press(WEB))
            print(f"RustFS {language} {version}: owned PID {pid}; Console root navigates to HTML; "
                  "anonymous and incorrect credentials rejected", flush=True)
            if language == "en":
                assert s3(api, bucket, "PUT", credentials=credentials)[0] == 200
                assert s3(api, key, "PUT", PAYLOAD, credentials)[0] == 200
                assert (data / ".rustfs.sys").is_dir() and (data / bucket[1:]).is_dir()
            assert s3(api, key, credentials=credentials)[::2] == (200, PAYLOAD)

            step(press("tab-logs") + wait(LOG) + enabled("log-clear") + shot("log")
                 + press("tab-error-log") + wait(LOG) + enabled("log-clear") + shot("error-log"))
            if language == "en":
                step(config_page() + press("tab-code") + wait(CODE) + edit_text(disabled)
                     + press("config-save") + save_notice(language)
                     + press("tab-service") + enabled(stop))
                wait_stopped([console], [pid])
                replaced = verify_running(binary, data, api, None, credentials)
                assert replaced != pid and not listen_owners(console)
                assert s3(api, key, credentials=credentials)[::2] == (200, PAYLOAD)
                step(press(WEB) + label("RustFS Console is disabled.") + shot("console-disabled")
                     + press("notice-close") + press(stop) + enabled(start) + absent(WEB))
                wait_stopped([api, console], [replaced])
                step(config_page() + press("tab-common") + selected("common"))
                print(f"RustFS {version}: config-save restarted the same volume as PID {replaced}, "
                      "Console disabled; explicit Stop released both endpoints", flush=True)
            else:
                package = "package-" + version
                step(press("tab-versions") + press(package) + press("version-delete-force")
                     + wait("version-delete-input")
                     + 'await app.paste("id:version-delete-input", {text:"Force Delete"})\n'
                     + shot("uninstall-running") + press("version-delete-confirm")
                     + f'await app.waitUntil(() => app.accessibility("id:{package}")?.label.startsWith("安装 "))\n'
                     + press("tab-service") + label("暂无数据") + absent(WEB))
                wait_stopped([api, console], [pid])
                assert not binary.parent.exists() and conf.read_text() == saved
                assert (data / bucket[1:]).is_dir() and (data / ".rustfs.sys").is_dir()
                print(f"RustFS {version}: authenticated identical object after app reopen; "
                      "uninstall while running retained configuration, logs and volume", flush=True)
            for stream in ("out", "error"):
                log = owner / f"rustfs-{version}-start-{stream}.log"
                assert log.is_file()
                contents = log.read_bytes()
                assert not any(secret.encode() in contents for secret in credentials)
    if version.endswith("preview.1"):
        assert json.loads((owner / "storage.json").read_text()) == {
            str(binary): dict(path=str(data), dev=data.stat().st_dev, inode=data.stat().st_ino)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--archive-dir", type=Path, help="With both official RustFS ZIPs named rustfs-<version>.zip")
    parser.add_argument("--online", choices=tuple(RELEASES), help="Cold install of the chosen release")
    parser.add_argument("--version", choices=tuple(RELEASES), action="append", help="Exercise only selected release(s)")
    stages = parser.add_mutually_exclusive_group()
    stages.add_argument("--empty-only", action="store_true")
    stages.add_argument("--skip-empty", action="store_true")
    args = parser.parse_args()
    if sys.platform != "darwin" or subprocess.check_output(["/usr/bin/uname", "-m"], text=True).strip() != "arm64":
        parser.error("This AppKit verification requires macOS arm64.")
    versions = {} if args.empty_only else dict.fromkeys(args.version or RELEASES)
    for version in versions:
        if args.online == version:
            continue
        if not args.archive_dir:
            parser.error(f"Provide --archive-dir or --online {version}.")
        archive = (args.archive_dir / f"rustfs-{version}.zip").resolve(strict=True)
        with archive.open("rb") as source:
            assert file_digest(source, "sha256").hexdigest() == RELEASES[version], archive
        versions[version] = archive
    output = args.screenshots_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="flyenv-rustfs-appkit-") as directory:
        base = Path(directory).resolve()
        env = application_environment(base, base / "fnm", base / "nvm")
        if not args.skip_empty:
            verify_empty(base / "empty", env, output)
        for version, archive in versions.items():
            shots = output / version
            shots.mkdir(exist_ok=True)
            release_workflow(base / version, env, shots, version, archive)


if __name__ == "__main__":
    main()
