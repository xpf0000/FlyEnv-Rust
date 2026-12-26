# Fixed macOS enrollment. Only the verified root-private copy runs.
set -eu
umask 077
for dir in /private /private/var /private/var/root; do
  [ -d "$dir" ] && [ ! -L "$dir" ] || exit 1
done
if [ "$6" = production ]; then
  app=${1%/Contents/Resources/helper/flyenv-helper}
  [ "$app" != "$1" ] || exit 1
  for resource in "$app" "$app/Contents" "$app/Contents/Resources" "$app/Contents/Resources/helper" "$app/Contents/Info.plist" "$1"; do
    [ ! -L "$resource" ] || exit 1
  done
  /usr/bin/codesign --verify --deep --strict --all-architectures -R '=identifier "com.flyenv.native.poc" and anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] and certificate leaf[field.1.2.840.113635.100.6.1.13] and certificate leaf[subject.OU] = "956BZQ2F2P"' "$app"
  [ "$(/usr/libexec/PlistBuddy -c 'Print :FlyEnvHelperProtocolVersion' "$app/Contents/Info.plist")" = 51 ] || exit 1
fi
stage=$(/usr/bin/mktemp -d /private/var/root/flyenv-helper-install.XXXXXXXX)
trap '/bin/rm -rf "$stage"' EXIT
/bin/chmod -N "$stage"
[ -f "$1" ] && [ ! -L "$1" ] || exit 1
/bin/cat "$1" > "$stage/flyenv-helper"
/bin/chmod 0700 "$stage/flyenv-helper"
if [ "$6" = production ]; then
  /usr/bin/codesign --verify --strict --all-architectures -R '=identifier "flyenv-helper" and anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] and certificate leaf[field.1.2.840.113635.100.6.1.13] and certificate leaf[subject.OU] = "956BZQ2F2P"' "$stage/flyenv-helper"
else
  # The debug binary embeds the digest at compile time. Recheck the private
  # copy after authorization, before running any installer command.
  [ "${#6}" = 64 ] || exit 1
  [ "$(/usr/bin/shasum -a 256 "$stage/flyenv-helper" | /usr/bin/cut -d' ' -f1)" = "$6" ] || exit 1
  /usr/bin/codesign --verify --strict -R '=identifier "flyenv-helper"' "$stage/flyenv-helper"
fi
# Installer and launchd definition are embedded in the native application.
printf '%s' "$4" > "$stage/install.sh"
printf '%s' "$5" > "$stage/com.flyenv.helper.plist"
/bin/sh "$stage/install.sh" "$stage/flyenv-helper" "$stage/com.flyenv.helper.plist" "$2" "$3"
