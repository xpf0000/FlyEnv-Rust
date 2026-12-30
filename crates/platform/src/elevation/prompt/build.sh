#!/bin/sh
# Build a fixed, non-interactive applet. Only macOS owns the password prompt.
set -eu
umask 022
cd "$(/usr/bin/dirname "$0")"
dest=$1
profile=$2
case "$dest" in /*/FlyEnv.app) ;; *) exit 2 ;; esac
[ ! -e "$dest" ] && [ ! -L "$dest" ] || exit 2
if [ "$profile" != production ]; then
  case "$profile" in *[!0-9a-f]*) exit 2 ;; esac
  [ "${#profile}" -eq 64 ] || exit 2
fi
stage=$(/usr/bin/mktemp -d "${dest%/*}/.flyenv-prompt.XXXXXXXX")
trap '/bin/rm -rf "$stage"' EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
app="$stage/FlyEnv.app"
# Store exact UTF-8 bytes in the signed script, including line endings. No
# caller can supply a command, installer script, job definition or digest.
bootstrap=$(/usr/bin/base64 -i ../../install-helper.sh)
installer=$(/usr/bin/base64 -i ../../helper/flyenv-helper-init.sh)
job=$(/usr/bin/base64 -i ../../helper/com.flyenv.helper.plist)
[ -n "$bootstrap" ] && [ -n "$installer" ] && [ -n "$job" ]
/usr/bin/sed -e "s|@BOOTSTRAP@|$bootstrap|g" -e "s|@INSTALLER@|$installer|g" \
  -e "s|@JOB@|$job|g" -e "s|@PROFILE@|$profile|g" main.applescript > "$stage/main.applescript"
/usr/bin/osacompile -x -o "$app" "$stage/main.applescript"
info="$app/Contents/Info.plist"
/usr/bin/plutil -replace CFBundleIdentifier -string com.flyenv.native.poc.helper-prompt "$info"
/usr/bin/plutil -replace CFBundleName -string 'FlyEnv Password Prompt' "$info"
/usr/bin/plutil -replace CFBundleIconFile -string applet.icns "$info"
/usr/bin/plutil -replace LSUIElement -bool true "$info"
/usr/bin/plutil -replace FlyEnvHelperAuthorization -string "$profile" "$info"
/bin/cat Icon.icns > "$app/Contents/Resources/applet.icns"
/usr/bin/codesign --force --sign - --timestamp=none "$app"
/usr/bin/codesign --verify --strict --all-architectures "$app"
/bin/mv "$app" "$dest"
