"""Exercise the actual GTK application and Helper inside an offline Debian 13 VM.

The guest has no disk, network or host mounts. It creates a private X server
and uses its own temporary user to install the packaged service.
"""

import base64
import gzip
from pathlib import Path
import re
import runpy
import struct
import subprocess

LINUX = runpy.run_path(str(Path(__file__).with_name("verify-helper-linux.py")))
PACKAGES = """
adwaita-icon-theme base-files bash busybox-static ca-certificates coreutils dbus dbus-bin
dbus-daemon dbus-session-bus-common dbus-system-bus-common dbus-x11
dconf-gsettings-backend dconf-service debconf debianutils findutils fontconfig
fontconfig-config fonts-dejavu-core fonts-dejavu-mono gcc-14-base grep
gsettings-desktop-schemas gtk-update-icon-cache hicolor-icon-theme init-system-helpers
iproute2 kmod libacl1 libapparmor1 libatomic1 libattr1 libaudit-common libaudit1
libavahi-client3 libavahi-common-data libavahi-common3 libblkid1 libbpf1 libbrotli1
libbsd0 libbz2-1.0 libc-bin libc6 libcairo-gobject2 libcairo-script-interpreter2
libcairo2 libcap-ng0 libcap2 libcap2-bin libcloudproviders0 libcolord2 libcom-err2
libcrypt1 libcups2t64 libdatrie1 libdb5.3t64 libdbus-1-3 libdconf1 libdeflate0
libdrm-amdgpu1 libdrm-common libdrm2 libedit2 libegl-mesa0 libegl1 libelf1t64 libepoxy0
libexpat1 libffi8 libfontconfig1 libfontenc1 libfreetype6 libfribidi0 libgbm1 libgcc-s1
libgdk-pixbuf-2.0-0 libgdk-pixbuf2.0-common libgl1 libgl1-mesa-dri libgles2
libglib2.0-0t64 libglib2.0-bin libglib2.0-data libglvnd0 libglx-mesa0 libglx0 libgmp10
libgnutls30t64 libgraphene-1.0-0 libgraphite2-3 libgssapi-krb5-2 libgtk-4-1 libgtk-4-bin
libgtk-4-common libharfbuzz-subset0 libharfbuzz0b libhogweed6t64 libice6 libidn2-0
libjbig0 libjpeg62-turbo libk5crypto3 libkeyutils1 libkmod2 libkrb5-3 libkrb5support0
liblastlog2-2 liblcms2-2 liblerc4 libllvm19 liblsof0 liblzma5 liblzo2-2 libmd0 libmnl0
libmount1 libncursesw6 libnettle8t64 libp11-kit0 libpam-modules libpam-modules-bin
libpam-runtime libpam0g libpango-1.0-0 libpangocairo-1.0-0 libpangoft2-1.0-0 libpcre2-8-0
libpixman-1-0 libpng16-16t64 libproc2-0 libseccomp2 libselinux1 libsensors-config
libsensors5 libsharpyuv0 libsm6 libsmartcols1 libsodium23 libsqlite3-0 libssl3t64
libstdc++6 libsystemd-shared libsystemd0 libtasn1-6 libthai-data libthai0 libtiff6
libtinfo6 libtirpc-common libtirpc3t64 libudev1 libunistring5 libunwind8 libuuid1
libvulkan1 libwayland-client0 libwayland-egl1 libwayland-server0 libwebp7 libwrap0
libx11-6 libx11-data libx11-xcb1 libxau6 libxaw7 libxcb-dri3-0 libxcb-glx0
libxcb-present0 libxcb-randr0 libxcb-render0 libxcb-shape0 libxcb-shm0 libxcb-sync1
libxcb-xfixes0 libxcb1 libxcomposite1 libxcursor1 libxdamage1 libxdmcp6 libxdo3 libxext6
libxfixes3 libxfont2 libxft2 libxi6 libxinerama1 libxkbcommon0 libxkbfile1 libxml2
libxmu6 libxmuu1 libxpm4 libxrandr2 libxrender1 libxshmfence1 libxt6t64 libxtables12
libxtst6 libxv1 libxxf86dga1 libxxf86vm1 libz3-4 libzstd1 lsb-base lsof mesa-libgallium
mount openssl openssl-provider-legacy procps sed shared-mime-info sudo systemd
systemd-sysv sysvinit-utils util-linux x11-common x11-utils x11-xkb-utils xauth xdotool
xkb-data xserver-common xvfb zlib1g
""".split()

POLICY_PACKAGES = """
accountsservice adduser at-spi2-common base-passwd libaccountsservice0 libatk-bridge2.0-0t64
libatk1.0-0t64 libatspi2.0-0t64 libdebconfclient0 libduktape207 libgtk-3-0t64 libgtk-3-common
libpam-systemd libpolkit-agent-1-0 libpolkit-gobject-1-0 libsemanage-common libsemanage2
libsepol2 libwayland-cursor0 login.defs lxpolkit lxsession-data mate-polkit mate-polkit-common
passwd pkexec polkitd sgml-base xml-core
""".split()

# These scripts are only ever embedded in the guest’s ephemeral initramfs.
ROOT = r"""#!/usr/bin/bash
set -euo pipefail
test "$(cat /run/flyenv-isolated)" = VIRTUAL_ONLY
test "$(cat /etc/hostname)" = helper-test
test "$PPID" = 1
exec >/dev/hvc0 2>&1
trap 'status=$?; echo "GUEST_DONE status=$status"; /bin/busybox poweroff -f' EXIT
export SYSTEMD_PAGER=cat SYSTEMD_COLORS=0
ip link set lo up
echo "127.0.0.1 helper-test" >> /etc/hosts
if [[ "$(cat /scenario)" = policy-readonly ]]; then
  # Reject an actual root write, while still allowing valid registration and
  # preview. Bind only the private guest file, never a host resource.
  mount --bind /etc/hosts /etc/hosts
  mount -o remount,bind,ro /etc/hosts
  if ( : >>/etc/hosts ) 2>/dev/null; then exit 1; fi
  echo "VERIFIED read-only system hosts"
fi
mkdir -p /run/dbus /var/lib/dbus /home/fly/.local/share/FlyEnv-Native-PoC /usr/local/share/ca-certificates /etc/ssl/certs
systemctl start dbus.socket
systemctl start dbus.service
export LANG=C.UTF-8 HOME=/home/fly USER=fly LOGNAME=fly XDG_RUNTIME_DIR=/run/user/1000
chmod 0700 "$XDG_RUNTIME_DIR"
dir="$HOME/.local/share/FlyEnv-Native-PoC"
echo '{"locale":"en","theme":"light","accent":"#409eff"}' > "$dir/settings.json"
echo '{"showItem":{"node":false},"onboardingVersion":1}' > "$dir/module-visibility.json"
chown -R 1000:1000 "$HOME"
mkdir -p /tmp/.X11-unix /var/cache/fontconfig
chmod 1777 /tmp/.X11-unix
glib-compile-schemas /usr/share/glib-2.0/schemas
for file in /usr/lib/*/gdk-pixbuf-2.0/gdk-pixbuf-query-loaders; do
  if test -x "$file"; then "$file" --update-cache; fi
done
fc-cache -f
if [[ "$(cat /scenario)" = policy-* ]]; then
  update-mime-database /usr/share/mime
  # Extracted Debian packages have no postinst run. Reproduce their mode
  # and system user in this one-use guest only. The stock admin rule is intact.
  systemd-sysusers /usr/lib/sysusers.d/polkit.conf
  sed -i 's/^sudo:x:27:$/sudo:x:27:fly/' /etc/group
  test "$(getent group sudo)" = "sudo:x:27:fly"
  chown root:polkitd /etc/polkit-1/rules.d
  chmod 750 /etc/polkit-1/rules.d
  chmod 755 /usr/share/polkit-1/rules.d
  chmod 4755 /usr/lib/polkit-1/polkit-agent-helper-1 /usr/bin/pkexec
  printf 'account required pam_unix.so\nsession required pam_systemd.so class=user\n' >/etc/pam.d/flyenv-desktop
  systemctl start systemd-journald.socket systemd-journald.service
  systemctl start systemd-logind
  systemctl start polkit
  if [[ "$(cat /scenario)" = policy-lost ]]; then
    # Stop only our freshly installed service between opening Site and the
    # first manual read. Start it independently after the user cancels.
    (
      for marker in stop start; do
        for i in {1..500}; do
          [[ -f /home/fly/request-"$marker" ]] && break
          sleep .15
        done
        test -f /home/fly/request-"$marker"
        systemctl "$marker" flyenv-helper
        touch /run/completed-"$marker"
      done
    ) &
  fi
  systemd-run --wait --pipe --uid=1000 --gid=1000 --working-directory=/home/fly \
    -p PAMName=flyenv-desktop --setenv=HOME=/home/fly --setenv=USER=fly --setenv=LANG=C.UTF-8 \
    --setenv=XDG_SESSION_TYPE=x11 --setenv=XDG_RUNTIME_DIR=/run/user/1000 \
    /usr/bin/dbus-run-session -- /usr/bin/bash /operate
else
  setpriv --reuid=1000 --regid=1000 --clear-groups dbus-run-session -- /usr/bin/bash /operate
fi
"""
OPERATE = r"""set -euo pipefail
test "$(cat /run/flyenv-isolated)" = VIRTUAL_ONLY
test "$(id -u)" = 1000
test "$(stat -c %u:%a /guest-ephemeral)" = 1000:400
export DISPLAY=:33 GDK_BACKEND=x11 GSK_RENDERER=cairo GTK_A11Y=none
export LIBGL_ALWAYS_SOFTWARE=1 GDK_SCALE=1
cd "$HOME"
mkdir /tmp/screen
Xvfb "$DISPLAY" -screen 0 1200x800x24 -fbdir /tmp/screen -ac -nolisten tcp >/tmp/xorg.log 2>&1 &
server=$!
trap 'kill "$server" || true' EXIT
for i in {1..50}; do
  if xdotool getdisplaygeometry >/dev/null 2>&1; then break; fi
  sleep .1
done
test "$(xdotool getdisplaygeometry)" = "1200 800"
frame() {
  sleep .5
  kill -0 "$app"
  echo "SCREEN $1"
  /bin/busybox gzip -c /tmp/screen/Xvfb_screen0 | base64
  echo "END $1"
}
scenario=$(cat /scenario)
visible_dialog() { xdotool search --onlyvisible --pid "$agent" 2>/dev/null; }
focus_dialog() {
  for i in {1..120}; do
    dialog=$(visible_dialog || true)
    if [[ "$dialog" =~ ^[0-9]+$ ]]; then break; fi
    sleep .1
  done
  [[ "$dialog" =~ ^[0-9]+$ ]]
  xdotool windowfocus "$dialog"
  sleep .5
  test "$(xdotool getwindowfocus)" = "$dialog"
  test "$(xdotool getwindowpid "$dialog")" = "$agent"
  pgrep -x pkexec >/dev/null
}
if [[ "$scenario" = policy-* ]]; then
  if [[ "$scenario" = policy-denied || "$scenario" = policy-refused ]]; then
    lxpolkit >/tmp/agent.log 2>&1 &
  else
    /usr/libexec/polkit-mate-authentication-agent-1 >/tmp/agent.log 2>&1 &
  fi
  agent=$!
  sleep 1.4
  kill -0 "$agent"
  # A real dismissal can be 126 or 127 depending on the desktop agent.
  # Measure it separately, without credentials or any application action.
  if [[ "$scenario" = policy-cancel || "$scenario" = policy-denied || "$scenario" = policy-refused ]]; then
    pkexec --disable-internal-agent /usr/bin/true >/dev/null 2>&1 &
    probe=$!
    focus_dialog
    xdotool key Escape
    wait "$probe" && rc=0 || rc=$?
    if [[ "$scenario" = policy-cancel ]]; then test "$rc" = 126; else test "$rc" = 127; fi
    echo "VERIFIED dialog exit $rc"
  fi
fi
/opt/FlyEnv/FlyEnv >/tmp/app.log 2>&1 &
app=$!
for i in {1..150}; do
  kill -0 "$app"
  id=$(xdotool search --onlyvisible --pid "$app" |head -1 || true)
  if [[ -n "$id" ]]; then break; fi
  sleep .1
done
test -n "$id"
xdotool windowfocus "$id" windowmove "$id" 0 0 windowsize "$id" 1200 800
sleep 2
click() {
  xdotool mousemove "$1" "$2"
  sleep .2
  xdotool click 1
  sleep .3
}
# Only type into FlyEnv's still-focused private PTY while sudo has disabled echo.
prompt() {
  local tty=
  for i in {1..120}; do
    tty=$(ps -C sudo -o tty= | /bin/busybox awk '/pts\/[0-9]+/ {print $1;exit}' || true)
    if [[ "$tty" =~ ^pts/[0-9]+$ ]] && stty -F "/dev/$tty" -a | grep -Eq '(^| )-echo([ ;]|$)'; then
      test "$(xdotool getwindowfocus)" = "$id"
      printf "PROMPT no-echo %s\n" "$tty"
      return
    fi
    sleep .1
  done
  echo "Expected an interactive sudo prompt inside the GTK window"
  return 1
}
released() {
  for i in {1..120}; do
    if ! pgrep -x sudo >/dev/null; then return; fi
    sleep .1
  done
  return 1
}
pid() { systemctl show flyenv-helper.service -p MainPID --value; }
install() {
  local initial="$1"
  prompt
  # Do not include the one-time secret in process arguments, logs or frames.
  head -c -1 /guest-ephemeral | xdotool type --clearmodifiers --delay 40 --file -
  xdotool key Return
  released
  verify "$initial"
}
verify() {
  local initial="$1" process
  for i in {1..120}; do
    process=$(pid)
    if [[ "$process" =~ ^[1-9][0-9]*$ && "$process" != "$initial" ]] &&
        [[ -S /run/flyenv-helper/helper.sock ]] && systemctl is-active -q flyenv-helper; then
      test "$(ps -o uid= -p "$process" | tr -d ' ')" = 0
      systemctl is-enabled -q flyenv-helper
      test -f /etc/flyenv-helper/policy.json
      test -r /etc/flyenv-helper/client.key
      echo "VERIFIED service $initial -> $process"
      if [[ "$scenario" = policy-write-error || "$scenario" = policy-readonly || "$scenario" = policy-late ]]; then return; fi
      for i in {1..70}; do
        if has_mappings /etc/hosts && has_mappings "$dir/app.hosts.txt"; then
          echo "VERIFIED hosts $target"
          return
        fi
        sleep .1
      done
      echo "Did not synchronize hosts"
      return 1
    fi
    sleep .1
  done
  return 1
}

absent() {
  ! pgrep -x sudo >/dev/null || return 1
  ! pgrep -x pkexec >/dev/null || return 1
  test ! -e /run/flyenv-helper/helper.sock
  test ! -e /etc/flyenv-helper/policy.json
  test ! -e /usr/local/bin/flyenv-helper
  echo "VERIFIED no installation"
}
finish_app() {
  local rc
  if [[ "$scenario" = policy-allow || "$scenario" = policy-quit ]]; then
    click 705 439
    for i in {1..100}; do
      if ! kill -0 "$app" 2>/dev/null; then break; fi
      sleep .1
    done
    if kill -0 "$app" 2>/dev/null; then return 1; fi
    wait "$app"
    if [[ "$scenario" = policy-allow ]]; then
      test "$(head -n 1 /etc/hosts)" = '# manual guest'
      ! grep -Fq "$target" /etc/hosts || return 1
      grep -Fq '127.0.0.1 helper-test' /etc/hosts
      echo "VERIFIED quit removed owned mappings and kept manual text"
    fi
  else
    kill "$app"
    wait "$app" && rc=0 || rc=$?
    [[ "$rc" = 143 || "$rc" = 0 ]]
  fi
  for i in {1..60}; do
    if ! pgrep -x sudo >/dev/null && ! pgrep -x pkexec >/dev/null &&
        ! pgrep -f '^/usr/lib/polkit-1/polkit-agent-helper-1( |$)' >/dev/null; then
      echo "VERIFIED no authorization processes after exit"
      return
    fi
    sleep .1
  done
  return 1
}
# Startup alone already writes app.hosts.txt. Use a new, unique registration
# after the first modal. With the default IPv6 preference, both names need
# exactly one mapping for each loopback address in each file.
has_mappings() {
  test -f "$1" && /bin/busybox awk -v host="$target" '
    $1 == "127.0.0.1" && $2 == host { main++ }
    $1 == "127.0.0.1" && $2 == "alt." host { alias++ }
    $1 == "::1" && $2 == host { main6++ }
    $1 == "::1" && $2 == "alt." host { alias6++ }
    $2 == host || $2 == "alt." host { total++ }
    END { exit !(main == 1 && alias == 1 && main6 == 1 && alias6 == 1 && total == 4) }
  ' "$1"
}
stage_hosts() {
  dir="$HOME/.local/share/FlyEnv-Native-PoC"
  target="$1.invalid"
  ! grep -Fq "$target" /etc/hosts || return 1
  mv "$dir/app.hosts.txt" "$dir/app.hosts.$1"
  printf '[{"id":"guest","name":"%s","type":"tomcat","alias":"alt.%s"}]\n' "$target" "$target" > "$dir/hosts/host.json"
}
tray_exit() {
  local tray menu quit_id
  # Exercise the actual app's published Exit command as an X11 panel would.
  # A root-level alert can take keys while the editor hides its entire card.
  tray=$(dbus-send --session --print-reply --dest=org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus.ListNames |
    /bin/busybox awk -F'"' -v item="org.kde.StatusNotifierItem-$app-" 'index($2,item)==1 { print $2 }')
  [[ "$tray" =~ ^org\.kde\.StatusNotifierItem-$app-[0-9]+$ ]]
  menu=$(dbus-send --session --print-reply --dest="$tray" /MenuBar com.canonical.dbusmenu.GetLayout int32:0 int32:1 array:string:label)
  quit_id=$(printf '%s\n' "$menu" | /bin/busybox awk '$1=="int32" {item=$2} /string "Exit"/ { print item }')
  [[ "$quit_id" =~ ^[1-9][0-9]*$ ]]
  dbus-send --session --print-reply --dest="$tray" /MenuBar com.canonical.dbusmenu.Event int32:"$quit_id" string:clicked variant:int32:0 uint32:0 >/dev/null
  echo "VERIFIED tray selected Exit"
}
manual_hosts() {
  local before preview key original
  before=$(sha256sum < /etc/hosts)
  preview=$(sha256sum < "$dir/app.hosts.txt")
  original=$(pid)
  sleep 3
  click 23 234
  frame manual-entry
  click 398 42
  frame manual-loaded
  click 511 80
  xdotool key --clearmodifiers ctrl+Home Home
  xdotool type --clearmodifiers --delay 40 '# manual guest'
  xdotool key Return
  frame manual-draft
  tray_exit
  frame manual-tray
  xdotool key Escape
  frame manual-tray-cancel
  kill -0 "$app"
  test "$before" = "$(sha256sum < /etc/hosts)"
  click 396 767
  frame manual-confirm
  test "$before" = "$(sha256sum < /etc/hosts)"
  xdotool key Escape
  frame manual-cancel
  test "$before" = "$(sha256sum < /etc/hosts)"
  for key in Tab Left; do
    xdotool key --clearmodifiers ctrl+s
    frame "manual-${key,,}"
    xdotool key "$key"
    sleep .2
    xdotool key Return
    frame "manual-${key,,}-cancel"
    test "$before" = "$(sha256sum < /etc/hosts)"
  done
  xdotool key --clearmodifiers ctrl+s
  frame manual-keyboard
  xdotool key Return
  sleep 1
  frame manual-applied
  test "$(head -n 1 /etc/hosts)" = '# manual guest'
  test "$before" = "$(tail -n +2 /etc/hosts | sha256sum)"
  test "$preview" = "$(sha256sum < "$dir/app.hosts.txt")"
  test "$original" = "$(pid)"
  echo "VERIFIED manual draft survived cancel and saved only the edited line"
  sleep 1.8
  click 322 28
  frame manual-return
  click 23 26
  frame manual-quit
}
first_read() {
  click 692 519
  sleep 3
  click 23 234
  frame "$scenario-site"
  click 398 42
  frame "$scenario-prompt"
  click 691 519
  frame "$scenario-cancel"
  absent
  sleep 3
  frame "$scenario-wait"
  # Request the file again through the existing Refresh action.
  click 1151 29
  frame "$scenario-retry"
}
same_prompt() {
  test "$(pgrep -x pkexec)" = "$authorization"
  test "$(visible_dialog)" = "$dialog"
  test "$(xdotool getwindowpid "$dialog")" = "$agent"
  ! pgrep -x sudo >/dev/null || return 1
}
wait_for_timeout() {
  # The renderer releases its IPC listener after five minutes. The OS
  # prompt must remain alive. Move it aside to inspect the application.
  while (( SECONDS - started < 302 )); do
    kill -0 "$app"
    sleep 1
  done
  same_prompt
  test ! -S /run/flyenv-helper/helper.sock
  test ! -f "$dir/app.hosts.txt"
  xdotool windowfocus "$id"
  if [[ "$scenario" = policy-timeout ]]; then
    frame policy-expired
  else
    frame "$scenario-expired"
  fi
  xdotool key Return
  frame "$scenario-dismissed"
  same_prompt
  echo "VERIFIED renderer timeout with the original authorization still pending"
}
absent
if [[ "$scenario" = policy-* ]]; then
  frame "$scenario-request"
  if [[ "$scenario" = policy-late || "$scenario" = policy-pending ]]; then first_read; fi
  stage_hosts policy
  if [[ "$scenario" = policy-write-error ]]; then
    # The registry can change after a prompt opens. A broken registration
    # must not turn a completed installation into a failure or another request.
    printf '{' > "$dir/hosts/host.json"
  fi
  hosts_before=$(sha256sum /etc/hosts)
  started=$SECONDS
  click 770 519
  focus_dialog
  frame "$scenario"
  test "$(xdotool getwindowfocus)" = "$dialog"
  test "$(xdotool getwindowpid "$dialog")" = "$agent"
  authorization=$(pgrep -x pkexec)
  [[ "$authorization" =~ ^[1-9][0-9]*$ ]]
  case "$scenario" in
    policy-timeout|policy-late|policy-pending|policy-quit|policy-refused)
      xdotool windowmove "$dialog" 748 0
      if [[ "$scenario" = policy-quit ]]; then
        xdotool windowfocus "$id"
        tray_exit
        frame policy-quit-confirm
        same_prompt
        finish_app
        absent
        ! visible_dialog >/dev/null || exit 1
        test "$(sha256sum /etc/hosts)" = "$hosts_before"
        test ! -f "$dir/app.hosts.txt"
        echo "VERIFIED shutdown interrupted authorization without installation"
        kill "$agent"
        exit 0
      fi
      wait_for_timeout
      if [[ "$scenario" = policy-pending ]]; then
        # A read while authorization is outstanding still fails. It cannot
        # raise another install question, attach a new waiter or reload.
        xdotool windowmove "$dialog" 4 470
        click 1151 29
        frame policy-pending-read
        sleep 3
        frame policy-pending-waiting
        same_prompt
        test ! -f "$dir/app.hosts.txt"
        test "$(sha256sum /etc/hosts)" = "$hosts_before"
        echo "VERIFIED pending read kept one authorization"
        xdotool windowfocus "$dialog"
        sleep .3
        test "$(xdotool getwindowfocus)" = "$dialog"
        xdotool key Escape
        for i in {1..120}; do
          if ! pgrep -x pkexec >/dev/null && ! visible_dialog >/dev/null; then break; fi
          sleep .1
        done
        absent
        ! visible_dialog >/dev/null || exit 1
        xdotool windowfocus "$id"
        frame policy-pending-ended
        click 1151 29
        frame policy-pending-again
        click 770 519
        focus_dialog
        frame policy-pending-new
        last="$authorization"
        authorization=$(pgrep -x pkexec)
        [[ "$authorization" =~ ^[1-9][0-9]*$ && "$authorization" != "$last" ]]
        same_prompt
        echo "VERIFIED fresh authorization only after cancellation and a new confirmed read"
      fi
      xdotool windowfocus "$dialog"
      sleep .3
      ;;
  esac
  same_prompt
  test "$(xdotool getwindowfocus)" = "$dialog"
  case "$scenario" in
    policy-cancel|policy-denied|policy-refused|policy-timeout) xdotool key Escape ;;
    *)
      head -c -1 /guest-ephemeral | xdotool type --clearmodifiers --delay 40 --file -
      xdotool key Return
      ;;
  esac
  for i in {1..120}; do
    if ! pgrep -x pkexec >/dev/null && ! visible_dialog >/dev/null; then break; fi
    sleep .1
  done
  if pgrep -x pkexec >/dev/null || visible_dialog >/dev/null; then exit 1; fi
  xdotool windowfocus "$id"
  case "$scenario" in
    policy-allow)
      verify 0
      frame policy-installed
      manual_hosts
      ;;
    policy-late)
      verify 0
      sleep .4
      frame policy-late-success
      sleep 3
      frame policy-late-ready
      test ! -f "$dir/app.hosts.txt"
      test "$(sha256sum /etc/hosts)" = "$hosts_before"
      click 1151 29
      frame policy-late-refresh
      test ! -f "$dir/app.hosts.txt"
      test "$(sha256sum /etc/hosts)" = "$hosts_before"
      echo "VERIFIED late success did not resynchronize or replay the read"
      ;;
    policy-pending)
      verify 0
      frame policy-pending-success
      sleep 3
      frame policy-pending-ready
      click 1151 29
      frame policy-pending-refresh
      has_mappings /etc/hosts
      has_mappings "$dir/app.hosts.txt"
      ;;
    policy-lost)
      verify 0
      frame outage-installed
      sleep 3
      click 23 234
      frame outage-site
      before=$(sha256sum < /etc/hosts)
      outage() {
        touch "$HOME/request-$1"
        for i in {1..120}; do
          if [[ -f /run/completed-"$1" ]]; then return; fi
          sleep .1
        done
        return 1
      }
      original=$(pid)
      outage stop
      test "$(pid)" = 0
      click 393 44
      frame outage-prompt
      click 691 519
      frame outage-cancel
      test "$(pid)" = 0
      test "$before" = "$(sha256sum < /etc/hosts)"
      ! pgrep -x pkexec >/dev/null || exit 1
      ! pgrep -x sudo >/dev/null || exit 1
      outage start
      for i in {1..80}; do
        if [[ -S /run/flyenv-helper/helper.sock ]] && systemctl is-active -q flyenv-helper; then break; fi
        sleep .1
      done
      [[ "$(pid)" != "$original" && "$(pid)" != 0 ]]
      test -S /run/flyenv-helper/helper.sock
      sleep 2.8
      frame outage-wait
      click 1151 29
      frame outage-refresh
      test "$before" = "$(sha256sum < /etc/hosts)"
      echo "VERIFIED cancelled outage did not repair, replay or change hosts"
      ;;
    policy-write-error|policy-readonly)
      verify 0
      sleep .65
      if [[ "$scenario" = policy-write-error ]]; then
        frame policy-unsynced
        test "$(cat "$dir/hosts/host.json")" = '{'
        test ! -f "$dir/app.hosts.txt"
      else
        frame policy-rejected-write
        has_mappings "$dir/app.hosts.txt"
        ! grep -Fq "$target" /etc/hosts || exit 1
        echo "VERIFIED denied system write preserved local preview"
      fi
      test "$(sha256sum /etc/hosts)" = "$hosts_before"
      ! pgrep -x pkexec >/dev/null || exit 1
      ! pgrep -x sudo >/dev/null || exit 1
      echo "VERIFIED failed sync left system hosts unchanged"
      ;;
    policy-cancel|policy-timeout)
      sleep 1
      if [[ "$scenario" = policy-cancel ]]; then frame policy-cancelled; else frame policy-timeout-cancel; fi
      absent
      test ! -f "$dir/app.hosts.txt"
      test "$(sha256sum /etc/hosts)" = "$hosts_before"
      ! grep -Fq "$target" /etc/hosts || exit 1
      finish_app
      kill "$agent"
      exit 0
      ;;
    policy-denied|policy-refused)
      prompt
      if [[ "$scenario" = policy-refused ]]; then
        test ! -f "$dir/app.hosts.txt"
        test "$(sha256sum /etc/hosts)" = "$hosts_before"
        frame policy-refused-fallback
      else
        frame policy-fallback
      fi
      click 465 372
      install 0
      if [[ "$scenario" = policy-refused ]]; then frame policy-refused-recovered; else frame policy-recovered; fi
      ;;
  esac
  kill "$agent"
elif [[ "$scenario" = approval ]]; then
  frame request
  stage_hosts approval
  test ! -f /usr/bin/pkexec
  test ! -f /usr/bin/kdesudo
  click 770 519
  sleep 1
  frame fallback
  prompt
  click 465 372
  install 0
  frame approved
  click 1000 691
  frame back
else
  frame first
  click 692 520
  frame cancelled
  absent
  click 23 737
  xdotool mousemove 713 532 click --repeat 20 --delay 35 5
  sleep .8
  frame settings
  xdotool mousemove 228 651
  sleep .55
  frame scope-tip
  click 105 732
  sleep 1
  frame terminal
  prompt
  xdotool key Escape
  sleep .3
  click 1003 691
  prompt
  frame locked
  # In this isolated X server only, copy a visible part of the initial
  # sudo prompt before any credential has been entered. The selected text
  # must not turn Ctrl+C into an interrupt for the installation.
  current=$(pgrep -x sudo)
  xdotool mousemove 178 266 mousedown 1
  for x in 188 198 208 218 228 238; do xdotool mousemove "$x" 266; sleep .05; done
  xdotool mouseup 1
  frame terminal-selection
  xdotool key --clearmodifiers --delay 100 ctrl+c
  sleep .4
  # Keep the space and distinguish a trailing newline from an exact copy.
  # The same 60px horizontal drag in XTerm selects exactly seven cells.
  copied=$(timeout 3 xclip -selection clipboard -o && printf .)
  [[ "$copied" == "[sudo] ." ]]
  unset copied
  test "$current" = "$(pgrep -x sudo)"
  prompt
  echo "VERIFIED selected Ctrl+C copied output without interrupting sudo"
  click 445 353
  xdotool key --clearmodifiers --delay 100 ctrl+c
  sleep 1.8
  frame interrupted
  released
  absent
  click 1001 688
  frame retry
  stage_hosts retry
  click 105 732
  click 464 385
  install 0
  frame installed
  # The final installer message is a single logical line, wrapped across
  # two rows on this screen. Read only these known, public output rows.
  xdotool mousemove 178 323 mousedown 1
  for x in 195 215 235 255 275; do xdotool mousemove "$x" 323; sleep .05; done
  xdotool mousemove 295 342
  xdotool mouseup 1
  sleep .3
  frame terminal-wrapped
  xdotool key --clearmodifiers --delay 100 ctrl+c
  sleep .4
  result='Installed: fixed hosts editing, user service low-port binding, root Pure-Ftpd, PID directory repair.'
  copied=$(timeout 3 xclip -selection clipboard -o && printf .)
  if [[ "$copied" != "$result." && "${copied//$'\n'/}" == "$result." ]]; then
    echo "Unexpected newline in a wrapped output line"
  fi
  [[ "$copied" == "$result." ]]
  unset copied
  # Select just the last "p" before the wrap and "air." on the next
  # row. Several other words in the same message contain a "p".
  click 445 399
  xdotool mousemove 978 323 mousedown 1
  for x in 945 740 540 340 220; do xdotool mousemove "$x" 342; sleep .05; done
  xdotool mouseup 1
  sleep .3
  xdotool key --clearmodifiers --delay 100 ctrl+c
  sleep .4
  copied=$(timeout 3 xclip -selection clipboard -o && printf .)
  [[ "$copied" == "pair.." ]]
  unset copied
  echo "VERIFIED partial wrap with a repeated first character"
  # 'pa' also occurs in 'password'. This selection ends in the
  # first cell of the second row and must contain just two letters.
  click 445 399
  xdotool mousemove 978 323 mousedown 1
  for x in 945 740 540 340 185; do xdotool mousemove "$x" 342; sleep .05; done
  xdotool mouseup 1
  sleep .3
  xdotool key --clearmodifiers --delay 100 ctrl+shift+c
  sleep .4
  copied=$(timeout 3 xclip -selection clipboard -o && printf .)
  if [[ "$copied" == $'p\na.' ]]; then echo "Unexpected newline in the two-letter selection"; fi
  [[ "$copied" == "pa." ]]
  unset copied
  echo "VERIFIED repeated two-letter selection"
  # Extend the selection up to the end of systemd's symlink notice. The
  # real newline between the two messages must survive the same shortcut.
  click 445 399
  xdotool mousemove 178 304 mousedown 1
  for y in 312 320 328 336 342; do xdotool mousemove 295 "$y"; sleep .05; done
  xdotool mouseup 1
  sleep .3
  frame terminal-mixed
  xdotool key --clearmodifiers --delay 100 ctrl+shift+c
  sleep .4
  copied=$(timeout 3 xclip -selection clipboard -o && printf .)
  [[ "${copied%%$'\n'*}" == *"flyenv-helper.service"* ]]
  [[ "${copied#*$'\n'}" == "$result." ]]
  unset copied
  echo "VERIFIED wrapped selection copied as a single line"
  before=$(pid)
  click 1001 688
  sleep .4
  click 105 732
  prompt
  test "$before" = "$(pid)"
  frame maintenance
  stage_hosts maintenance
  click 464 385
  install "$before"
  frame repaired
  click 1029 143
  sleep .5
  frame finished
  test "$(pid)" != "$before"
fi
systemctl is-active flyenv-helper
installed=$(pid)
finish_app
test "$installed" = "$(pid)"
"""


LONG_WAIT = ("policy-timeout", "policy-late", "policy-pending", "policy-refused")


def desktop(disk, binaries, scenario):
    disk.boot(ROOT, timeout=410 if scenario in LONG_WAIT else 220)
    disk.add("scenario", scenario)
    disk.add("operate", OPERATE, 0o755)
    disk.executable("opt/FlyEnv/FlyEnv", binaries / "FlyEnv")
    disk.executable("opt/FlyEnv/helper/flyenv-helper", binaries / "test-helper")
    bundle = binaries / "frontend"
    for name in ("bundle.nshc", "app.json"):
        disk.add("opt/FlyEnv/nsh/" + name, (bundle / name).read_bytes())
    for item in sorted((bundle / "assets").rglob("*")):
        if item.is_file() and not item.is_symlink():
            disk.add("opt/FlyEnv/nsh/" + item.relative_to(bundle).as_posix(), item.read_bytes())


def check_hosts_frame(name, bgra):
    """Check the real 1200×800 guest, including occlusion the semantic tree misses."""
    def pixels(x, y, width, height):
        for row in range(y, y + height):
            start = 4800 * row + 4 * x
            for i in range(start, start + 4 * width, 4):
                yield bgra[i:i + 3]

    if name.startswith("manual-") and name not in ("manual-entry", "manual-return"):
        # This patch is empty editor space unless the frontmost confirmation
        # has a dark primary button. An occluded alert still takes Enter!
        expect_alert = name in ("manual-tray", "manual-confirm", "manual-tab", "manual-left", "manual-keyboard", "manual-quit")
        dark = sum(max(c) < 125 for c in pixels(620, 390, 150, 100))
        if (dark > 1500) != expect_alert:
            raise ValueError(f"{name}: confirmation visibility mismatch ({dark})")
    if name in ("locked", "terminal-selection", "interrupted"):
        scope = sum(max(c) < 163 for c in pixels(175, 185, 833, 62))
        prompt = sum(max(c) < 163 for c in pixels(175, 255, 230, 22))
        if scope < 2500 or (prompt > 200) != (name != "interrupted"):
            raise ValueError(f"{name}: scope or prompt moved during selection ({scope}, {prompt})")
        # GTK blends the selection tint at 30% on white. Count the fill
        # across the seven selected cells and reject any extra highlight.
        def selected(x, width):
            return sum(b > 250 and 203 <= g <= 211 and 174 <= r <= 183
                       for b, g, r in pixels(x, 256, width, 19))
        if (selected(176, 59) > 500) != (name == "terminal-selection") or selected(238, 160) > 50:
            raise ValueError(f"{name}: unexpected highlight in the password prompt")
    if name == "policy-quit-confirm" and sum(max(c) < 125 for c in pixels(620, 390, 150, 100)) < 1500:
        raise ValueError("Exit alert was not visible while authorization was pending")
    if name.endswith(("-expired", "-dismissed", "-timeout-cancel")):
        button = sum(max(c) < 125 for c in pixels(620, 462, 151, 130))
        content = sum(max(c) < 145 for c in pixels(445, 295, 296, 178))
        expired = name.endswith("-expired")
        if (button > 1100) != expired or (content > 1350) != expired:
            raise ValueError(f"{name}: renderer timeout visibility mismatch ({button}, {content})")
    if name in ("policy-late-success", "policy-pending-success"):
        green = sum(g > 142 and r < 155 and r < g - 30 and b < g - 44 for b, g, r in pixels(235, 20, 512, 48))
        if green < 300:
            raise ValueError(f"{name}: missing success notification ({green})")
    if name in ("policy-fallback", "policy-refused-fallback"):
        errors = sum(r > 200 and g < 151 for _, g, r in pixels(235, 20, 701, 48))
        if (errors > 220) != (name == "policy-refused-fallback"):
            raise ValueError(f"{name}: wrong global failure notification ({errors})")
    if name in ("policy-late-ready", "policy-late-refresh", "policy-pending-ready", "policy-pending-refresh"):
        ink = sum(max(c) < 160 for c in pixels(369, 60, 292, 260))
        if (ink > 300) != name.endswith("-refresh"):
            raise ValueError(f"{name}: unexpectedly read or missing hosts body ({ink})")
        mapped = sum(max(c) < 160 for c in pixels(375, 116, 270, 192))
        if (mapped > 1000) != (name == "policy-pending-refresh"):
            raise ValueError(f"{name}: unexpected site mappings ({mapped})")
    if name in ("outage-wait", "policy-pending-wait", "policy-late-wait", "policy-pending-ended"):
        if any(max(c) < 160 for c in pixels(310, 60, 250, 50)):
            raise ValueError(f"{name}: unexpected extra installer in the Linux editor")
    if name in ("outage-prompt", "outage-cancel", "outage-wait", "outage-refresh",
                "policy-late-prompt", "policy-late-cancel", "policy-late-wait", "policy-late-retry",
                "policy-pending-prompt", "policy-pending-cancel", "policy-pending-wait", "policy-pending-retry",
                "policy-pending-read", "policy-pending-waiting", "policy-pending-ended", "policy-pending-again"):
        approve = sum(b > 185 and r < 80 for b, _, r in pixels(730, 491, 80, 56))
        error = sum(r > 200 and g < 151 for _, g, r in pixels(235, 20, 701, 48))
        if ((approve > 600) != name.endswith(("-prompt", "-retry", "-again"))
                or (error > 300) != name.endswith(("-prompt", "-cancel", "-retry", "-read", "-again"))):
            raise ValueError(f"{name}: unexpected install prompt or read error ({approve}, {error})")
        if not name.endswith(("-prompt", "-retry", "-again")):
            ink = sum(max(c) < 160 for c in pixels(375, 105, 270, 194))
            if (ink > 1000) != (name == "outage-refresh"):
                raise ValueError(f"{name}: unexpected hosts body ({ink})")


def screenshot(raw, target):
    # Xvfb -fbdir gives us an XWD header, colormap and a full BGRA framebuffer.
    data = gzip.decompress(base64.b64decode(raw.replace("\n", ""), validate=True))
    header = struct.unpack_from(">25I", data)
    if header[1:6] != (7, 2, 24, 1200, 800) or header[7] != 0 or header[11:13] != (32, 4800):
        raise ValueError("Unexpected XWD format")
    offset = header[0] + 12 * header[19]
    if len(data) != offset + 4800 * 800:
        raise ValueError("Incomplete X11 framebuffer")
    subprocess.run(["magick", "-size", "1200x800", "-depth", "8", "bgra:-",
                    "-alpha", "off", "-strip", "png:" + str(target)], input=data[offset:], check=True)
    check_hosts_frame(target.stem, data[offset:])


FRAMES = {
    "settings": ("first cancelled settings scope-tip terminal locked terminal-selection interrupted retry "
                 "installed terminal-wrapped terminal-mixed maintenance repaired finished"),
    "approval": "request fallback approved back",
    "policy-allow": ("policy-allow-request policy-allow policy-installed manual-entry manual-loaded "
                     "manual-draft manual-tray manual-tray-cancel manual-confirm manual-cancel manual-tab manual-tab-cancel manual-left "
                     "manual-left-cancel manual-keyboard manual-applied manual-return manual-quit"),
    "policy-lost": ("policy-lost-request policy-lost outage-installed outage-site outage-prompt "
                    "outage-cancel outage-wait outage-refresh"),
    "policy-write-error": "policy-write-error-request policy-write-error policy-unsynced",
    "policy-readonly": "policy-readonly-request policy-readonly policy-rejected-write",
    "policy-cancel": "policy-cancel-request policy-cancel policy-cancelled",
    "policy-quit": "policy-quit-request policy-quit policy-quit-confirm",
    "policy-timeout": ("policy-timeout-request policy-timeout policy-expired "
                       "policy-timeout-dismissed policy-timeout-cancel"),
    "policy-late": ("policy-late-request policy-late-site policy-late-prompt policy-late-cancel "
                    "policy-late-wait policy-late-retry policy-late policy-late-expired policy-late-dismissed "
                    "policy-late-success policy-late-ready policy-late-refresh"),
    "policy-pending": ("policy-pending-request policy-pending-site policy-pending-prompt policy-pending-cancel "
                      "policy-pending-wait policy-pending-retry policy-pending policy-pending-expired "
                      "policy-pending-dismissed policy-pending-read policy-pending-waiting policy-pending-ended "
                      "policy-pending-again policy-pending-new policy-pending-success policy-pending-ready policy-pending-refresh"),
    "policy-denied": "policy-denied-request policy-denied policy-fallback policy-recovered",
    "policy-refused": ("policy-refused-request policy-refused policy-refused-expired policy-refused-dismissed "
                       "policy-refused-fallback policy-refused-recovered"),
}


def verify(args, scenario):
    def setup(disk, binaries):
        desktop(disk, binaries, scenario)

    packages = PACKAGES + POLICY_PACKAGES if scenario.startswith("policy-") else PACKAGES
    if scenario == "settings":
        packages = packages + ["xclip"]
    log = LINUX["run_guest"](args, setup, packages, timeout=440 if scenario in LONG_WAIT else 240)
    frames = {}

    def capture(match):
        name, frame = match.groups()
        if name in frames:
            raise ValueError("Repeated guest screenshot " + name)
        frames[name] = frame
        return "Captured " + name

    log = re.sub(r"(?ms)^SCREEN ([a-z0-9-]+)\n(.*?)^END \1$", capture, log)
    # Never dump framebuffer payloads to the host's console on capture failure.
    lines = [line for line in log.splitlines() if not re.fullmatch(r"[A-Za-z0-9+/=]{48,}", line)]
    print("\n".join(lines[-30:]))
    for name, frame in frames.items():
        screenshot(frame, args.screenshots_dir / (name + ".png"))
    transitions = re.findall(r"^VERIFIED service (\d+) -> (\d+)$", log, re.M)
    expected = {
        "settings": ["retry", "maintenance"],
        "approval": ["approval"],
        "policy-cancel": [],
        "policy-quit": [],
        "policy-timeout": [],
        "policy-late": [],
        "policy-readonly": [],
        "policy-write-error": [],
    }.get(scenario, ["policy"])
    failed_sync = scenario in ("policy-write-error", "policy-readonly")
    installed = len(expected) + int(failed_sync or scenario == "policy-late")
    absences = {"settings": 3, "policy-quit": 2, "policy-cancel": 2,
                "policy-timeout": 2, "policy-late": 2, "policy-pending": 3}.get(scenario, 1)
    hosts = re.findall(r"^VERIFIED hosts ([a-z]+)\.invalid$", log, re.M)
    if ("GUEST_DONE status=0" not in lines or ("active" in lines) != bool(installed)
            or list(frames) != FRAMES[scenario].split()
            or lines.count("VERIFIED no installation") != absences
            or lines.count("VERIFIED no authorization processes after exit") != 1
            or ("VERIFIED dialog exit 126" in lines) != (scenario == "policy-cancel")
            or ("VERIFIED dialog exit 127" in lines) != (scenario in ("policy-denied", "policy-refused"))
            or ("VERIFIED tray selected Exit" in lines) != (scenario in ("policy-allow", "policy-quit"))
            or ("VERIFIED shutdown interrupted authorization without installation" in lines) != (scenario == "policy-quit")
            or ("VERIFIED renderer timeout with the original authorization still pending" in lines) != (scenario in LONG_WAIT)
            or ("VERIFIED pending read kept one authorization" in lines) != (scenario == "policy-pending")
            or ("VERIFIED fresh authorization only after cancellation and a new confirmed read" in lines) != (scenario == "policy-pending")
            or ("VERIFIED late success did not resynchronize or replay the read" in lines) != (scenario == "policy-late")
            or ("VERIFIED manual draft survived cancel and saved only the edited line" in lines) != (scenario == "policy-allow")
            or ("VERIFIED quit removed owned mappings and kept manual text" in lines) != (scenario == "policy-allow")
            or ("VERIFIED cancelled outage did not repair, replay or change hosts" in lines) != (scenario == "policy-lost")
            or ("VERIFIED read-only system hosts" in lines) != (scenario == "policy-readonly")
            or ("VERIFIED denied system write preserved local preview" in lines) != (scenario == "policy-readonly")
            or ("VERIFIED selected Ctrl+C copied output without interrupting sudo" in lines) != (scenario == "settings")
            or ("VERIFIED wrapped selection copied as a single line" in lines) != (scenario == "settings")
            or ("VERIFIED partial wrap with a repeated first character" in lines) != (scenario == "settings")
            or ("VERIFIED repeated two-letter selection" in lines) != (scenario == "settings")
            or ("VERIFIED failed sync left system hosts unchanged" in lines) != failed_sync
            or hosts != expected or len(transitions) != installed):
        raise SystemExit(f"Missing evidence for {scenario}")
    previous = "0"
    for before, after in transitions:
        if before != previous or after in (before, "0"):
            raise SystemExit(f"Service did not change for {scenario}")
        previous = after
    print("Verified", scenario, "in a fresh guest")


def main():
    parser = LINUX["arguments"](__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--scenario", choices=FRAMES, help="Run only one independent guest")
    args = parser.parse_args()
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    for scenario in ([args.scenario] if args.scenario else FRAMES):
        verify(args, scenario)


if __name__ == "__main__":
    main()
