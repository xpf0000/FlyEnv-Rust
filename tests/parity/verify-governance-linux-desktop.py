"""Run each real GTK page as an ordinary user in a fresh offline Debian ARM64 guest.

Pass a release runner named FlyEnv and its frontend directory in --binaries.
The UI uses a single publisher release per profile. Actual publisher downloads,
archive handling and command-level assertions run in verify-governance-linux.py.
"""
import json
from pathlib import Path
import re
import runpy
import tarfile
import zipfile

desktop = runpy.run_path(str(Path(__file__).with_name("verify-helper-linux-desktop.py")))
linux = desktop["LINUX"]
RELEASES = {
    "consul": ("2.1.1", "consul", "zip", "consul-2.json"),
    "etcd": ("3.7.5", "etcd", "zip", "etcd.yaml"),
    "rnacos": ("0.8.10", "rnacos", "tgz", "rnacos.env"),
    "temporal": ("1.33.0", "temporal-server", "tar.gz", "config/temporal-v1.33.0.yaml"),
    "temporal-cli": ("1.11.0", "temporal", "tar.gz", "temporal-cli-v1.11.0.conf"),
}

# Resolve via GTK's real GIO association. The only browser in this ephemeral
# guest accepts the exact expected loopback URL and checks the HTTP response.
RECEIVER = r"""#!/bin/bash
set -euo pipefail
test "$(cat /run/flyenv-isolated)" = VIRTUAL_ONLY
test "$(id -u)" = 1000
test "$#" = 1
echo "$1" >> /tmp/received
case "$1" in
  http://127.0.0.1:8500/ui/) port=8500; path=/ui/ ;;
  http://127.0.0.1:10848/rnacos/) port=10848; path=/rnacos/ ;;
  http://127.0.0.1:8233/) port=8233; path=/ ;;
  *) exit 9 ;;
esac
test "$1" = "$(cat /tmp/expected-url)"
exec 3<>/dev/tcp/127.0.0.1/"$port"
printf 'GET %s HTTP/1.1\r\nHost: 127.0.0.1:%s\r\nConnection: close\r\n\r\n' "$path" "$port" >&3
read -r -t 8 protocol code rest <&3
test "$code" = 200 || { test "$port" = 10848 && test "$code" = 302; }
echo "$1 $code" >> /tmp/opened
"""


OPERATE = r"""set -euo pipefail
test "$(cat /run/flyenv-isolated)" = VIRTUAL_ONLY
test "$(id -u)" = 1000
export DISPLAY=:33 GDK_BACKEND=x11 GSK_RENDERER=cairo GTK_A11Y=none
export LIBGL_ALWAYS_SOFTWARE=1 GDK_SCALE=1
unset FLYENV_POC_HOME
export XDG_CONFIG_HOME="$HOME/.config" FLYENV_DATA_ROOT="$HOME/legacy"
profile="$XDG_CONFIG_HOME/FlyEnv"
cd "$HOME"
mkdir /tmp/screen
Xvfb "$DISPLAY" -screen 0 1200x800x24 -fbdir /tmp/screen -ac -nolisten tcp >/tmp/xorg.log 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true; tail -20 /tmp/app.log || true' EXIT
for i in {1..50}; do xdotool getdisplaygeometry >/dev/null 2>&1 && break; sleep .1; done
test "$(xdotool getdisplaygeometry)" = "1200 800"
read -r flag version exe config lang < /release
dir="$FLYENV_DATA_ROOT/app/$flag/$version"
cache="$profile/$flag/cache"
mkdir -p "$cache" "$dir"
touch "$profile/$flag/initialized"
printf '["%s"]' "$version" >"$cache/versions-linux-arm64.json"
cp /release-bin "$dir/$exe"
chmod 700 "$dir/$exe"
cp /user.json "$profile/user.json"
frame() {
  sleep .7
  kill -0 "$app"
  echo "SCREEN $1"
  /bin/busybox gzip -c /tmp/screen/Xvfb_screen0 | base64
  echo "END $1"
}
click() {
  test "$(xdotool getwindowpid "$id")" = "$app"
  test "$(xdotool getwindowfocus)" = "$id"
  xdotool mousemove "$1" "$2"; sleep .25
  xdotool click 1; sleep .45
}
if test -x /receive-url; then
  apps="$HOME/.local/share/applications"
  mkdir -p "$apps"
  cat >"$apps/reader.desktop" <<END
[Desktop Entry]
Type=Application
Name=GuestReader
Exec=/receive-url %u
MimeType=x-scheme-handler/http;
Terminal=false
END
  printf '[Default Applications]\nx-scheme-handler/http=reader.desktop;\n' >"$XDG_CONFIG_HOME/mimeapps.list"
  if test "$flag" = temporal; then
    mkdir -p "$FLYENV_DATA_ROOT/app/temporal-ui"
    cp /ui-server "$FLYENV_DATA_ROOT/app/temporal-ui/"
    printf '2.61.0' > "$FLYENV_DATA_ROOT/app/temporal-ui/version.txt"
  fi
fi
# A non-interactive shell starts the runner with SIGINT ignored. The
# foreground UI companion has to be interruptible even in that environment.
/opt/FlyEnv/FlyEnv >/tmp/app.log 2>&1 &
app=$!
for i in {1..150}; do
  kill -0 "$app"
  id=$(xdotool search --onlyvisible --pid "$app" |head -1 || true)
  if [[ -n "$id" ]]; then break; fi
  sleep .1
done
test -n "$id"
xdotool windowfocus "$id" windowmove "$id" 0 0 windowsize "$id" 800 600
sleep 1
xdotool windowsize "$id" 1200 800
sleep 3
frame initial
# Decline the unrelated startup hosts prompt and expand from the narrow layout.
click 117 166
click 22 151
click 117 147
sleep 2
frame entered
click 329 39
frame service
click 486 39
frame config
test -s "$FLYENV_DATA_ROOT/server/$flag/$config"
click 399 39
frame versions
click 329 39
click 232 147
pidfile="$FLYENV_DATA_ROOT/server/pid/$flag.pid"
for i in {1..240}; do test -s "$pidfile" && break; sleep .2; done
frame running
pid=$(cat "$pidfile")
test "$pid" = "$(cat "$FLYENV_DATA_ROOT/server/$flag/$flag.pid")"
test "$(/bin/busybox readlink "/proc/$pid/exe")" = "$dir/$exe"
case "$flag" in
  consul) port=8500 ;;
  etcd) port=2379 ;;
  rnacos) port=8848 ;;
  temporal|temporal-cli) port=7233 ;;
esac
owner() { lsof -nP -a -t -iTCP:"$port" -sTCP:LISTEN || true; }
test "$(owner)" = "$pid"
panel=
if test -x /receive-url; then
  case "$flag" in
    consul) x=420; web=8500; path=/ui/ ;;
    rnacos) x=418; web=10848; path=/rnacos/ ;;
    temporal) x=434; web=8233; path=/ ;;
    temporal-cli) x=463; web=8233; path=/ ;;
  esac
  echo "http://127.0.0.1:$web$path" >/tmp/expected-url
  for attempt in 1 2; do
    click "$x" 108
    for i in {1..100}; do
      if test -e /tmp/opened && test "$(wc -l < /tmp/opened)" = "$attempt"; then break; fi
      sleep .2
    done
    test ! -e /tmp/received || cat /tmp/received
    test -e /tmp/opened && test "$(wc -l < /tmp/opened)" = "$attempt" || { frame web-failed; exit 1; }
    test "$(wc -l < /tmp/received)" = "$attempt"
    if test "$flag" = temporal; then
      panel_file="$FLYENV_DATA_ROOT/server/temporal/temporal-ui.pid"
      if test -z "$panel"; then panel="$(cat "$panel_file")"; fi
      test "$(cat "$panel_file")" = "$panel"
      test "$(/bin/busybox readlink "/proc/$panel/exe")" = "$FLYENV_DATA_ROOT/app/temporal-ui/ui-server"
    fi
    test "$(lsof -nP -a -t -iTCP:"$web" -sTCP:LISTEN)" = "${panel:-$pid}"
    test "$(owner)" = "$pid"
    echo "VERIFIED Web $flag $attempt $(tail -1 /tmp/opened) owner=${panel:-$pid}"
  done
  frame opened
  if test -n "$panel"; then
    ignored=$(/bin/busybox awk '/^SigIgn:/ {print $2}' "/proc/$panel/status")
    echo "UI companion $panel SigIgn=$ignored"
    test -n "$ignored" && (( (16#$ignored & 2) == 0 )) || exit 1
  fi
fi
click 992 216
for i in {1..350}; do
  test ! -e "/proc/$pid" && test ! -e "$pidfile" && break
  if (( i == 60 )); then
    frame stopping
    ps -o pid,ppid,pgid,stat,comm -p "$pid" ${panel:+-p "$panel"} || true
    test -z "$panel" || tail -6 "$FLYENV_DATA_ROOT/server/temporal/temporal-ui-start-error.log"
  fi
  sleep .2
done
test ! -e "/proc/$pid"
test ! -e "$pidfile"
test ! -e "$FLYENV_DATA_ROOT/server/$flag/$flag.pid"
test -z "$(owner)"
if test -n "$panel"; then
  test ! -e "/proc/$panel"
  test ! -e "$panel_file"
  test -z "$(lsof -nP -a -t -iTCP:"$web" -sTCP:LISTEN || true)"
fi
frame stopped
echo "VERIFIED $flag $lang $version start=$pid port=$port stop"
kill "$app"
wait "$app" || true
"""


def program(dist, flag):
    version, name, suffix, _ = RELEASES[flag]
    source = dist / f"{flag}-{version}.{suffix}"
    # etcd's original cache name ends in .zip even for its Linux tarball.
    if zipfile.is_zipfile(source):
        with zipfile.ZipFile(source) as archive:
            data = archive.read(name)
    else:
        with tarfile.open(source) as archive:
            [target] = [m for m in archive if m.isfile() and Path(m.name).name == name]
            data = archive.extractfile(target).read()
    if data[:6] != b"\x7fELF\x02\x01" or data[18:20] != b"\xb7\x00":
        raise ValueError("Expected an AArch64 ELF executable")
    return data


def verify(args, flag, language):
    web = args.web and flag != "etcd"

    def setup(disk, binaries):
        disk.boot(desktop["ROOT"], timeout=230)
        disk.add("scenario", "governance")
        disk.add("operate", OPERATE, 0o755)
        if web:
            disk.add("receive-url", RECEIVER, 0o755)
            if flag == "temporal":
                with tarfile.open(args.dist / "ui-server_2.61.0_linux_arm64.tar.gz") as package:
                    disk.add("ui-server", package.extractfile("ui-server").read(), 0o755)
        disk.executable("opt/FlyEnv/FlyEnv", binaries / "FlyEnv")
        bundle = binaries / "frontend"
        for item in [bundle / "app.json", bundle / "bundle.nshc", *sorted((bundle / "assets").rglob("*"))]:
            if item.is_file() and not item.is_symlink():
                disk.add("opt/FlyEnv/nsh/" + item.relative_to(bundle).as_posix(), item.read_bytes())
        inventory = json.loads((Path(__file__).resolve().parents[2] / "docs/v1/INVENTORY.json").read_text())
        visible = {item["id"].split(".", 1)[1]: item["id"] == "module." + flag
                   for item in inventory["entries"] if item["id"].startswith("module.")}
        disk.add("user.json", json.dumps({"setup": {
            "common": {"showItem": visible}, "lang": "en" if language == "en" else "zh-CN",
            "theme": "light" if language == "en" else "dark", "accent": "#409eff",
        }}))
        version, exe, _, config = RELEASES[flag]
        disk.add("release", f"{flag} {version} {exe} {config} {language}\n")
        disk.add("release-bin", program(args.dist, flag), 0o755)

    names = list(dict.fromkeys(desktop["PACKAGES"] + ["fonts-wqy-microhei", "lsof", "liblsof0", "procps", "libproc2-0"]))
    log = linux["run_guest"](args, setup, names, timeout=260)
    frames = []

    def capture(match):
        state, raw = match.groups()
        name = f"{flag}-{language}-{state}"
        desktop["screenshot"](raw, args.screenshots_dir / (name + ".png"))
        frames.append(state)
        return "Captured " + name

    log = re.sub(r"(?ms)^SCREEN ([a-z0-9-]+)\n(.*?)^END \1$", capture, log.replace("\r", ""))
    print(log, flush=True)
    if web and log.count("VERIFIED Web " + flag + " ") != 2:
        raise SystemExit("Missing independent verification of both browser clicks")
    expected = ["initial", "entered", "service", "config", "versions", "running"]
    if web:
        expected.append("opened")
    if "stopping" in frames:
        expected.append("stopping")
    if ("GUEST_DONE status=0" not in log or f"VERIFIED {flag} {language} " not in log
            or frames != [*expected, "stopped"]):
        raise SystemExit("Guest workflow incomplete")


if __name__ == "__main__":
    parser = linux["arguments"](__doc__)
    parser.add_argument("--dist", type=Path, required=True)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--module", action="append", choices=RELEASES)
    parser.add_argument("--language", action="append", choices=("en", "zh"))
    parser.add_argument("--web", action="store_true",
                        help="Verify GTK URL dispatch inside the guest. Temporal needs the UI archive in --dist.")
    options = parser.parse_args()
    options.screenshots_dir.mkdir(exist_ok=True, parents=True)
    for lang in options.language or ["en", "zh"]:
        for module in options.module or RELEASES:
            verify(options, module, lang)
