# Fixed macOS enrollment. Only the verified root-private copy runs.
set -eu
umask 077
invalid() { echo "FLYENV_HELPER_INSTALL_ERROR:$1:$2" >&2; exit 1; }
signature() { invalid helper_signature_invalid 'FlyEnv helper signature is invalid. Use an officially signed build.'; }
app_signature() { invalid helper_signature_invalid 'FlyEnv application signature or resources are invalid. Use an officially signed build.'; }
for dir in / /private /private/var /private/var/root; do
  [ -d "$dir" ] && [ ! -L "$dir" ] || invalid helper_acl_invalid "Invalid staging parent"
done
if [ "$6" = production ]; then
  app=${1%/Contents/Resources/helper/flyenv-helper}
  [ "$app" != "$1" ] || app_signature
  for resource in "$app" "$app/Contents" "$app/Contents/Resources" "$app/Contents/Resources/helper" "$app/Contents/Info.plist" "$1"; do
    [ ! -L "$resource" ] || invalid helper_signature_invalid 'Symlink in installer resource path'
  done
  /usr/bin/codesign --verify --deep --strict --all-architectures -R '=identifier "com.flyenv.native.poc" and anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] and certificate leaf[field.1.2.840.113635.100.6.1.13] and certificate leaf[subject.OU] = "956BZQ2F2P"' "$app" || app_signature
  [ "$(/usr/libexec/PlistBuddy -c 'Print :FlyEnvHelperProtocolVersion' "$app/Contents/Info.plist")" = 51 ] || invalid helper_version_mismatch "Unsupported signed helper installation protocol"
else
  echo 'Explicit administrator development installation: locally signed helper and embedded installer.' >&2
fi
stage=$(/usr/bin/mktemp -d /private/var/root/flyenv-helper-install.XXXXXXXX)
trap '/bin/rm -rf "$stage"' EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
/bin/chmod -N "$stage"
[ -f "$1" ] && [ ! -L "$1" ] || signature
/bin/cat "$1" > "$stage/flyenv-helper"
# The script and job definition come from the native application.
printf '%s' "$4" > "$stage/install.sh"
printf '%s' "$5" > "$stage/com.flyenv.helper.plist"
/bin/chmod 0700 "$stage" "$stage/flyenv-helper"
/usr/bin/xattr -dr com.apple.quarantine "$stage/flyenv-helper" "$stage/install.sh" "$stage/com.flyenv.helper.plist"
if [ "$6" = production ]; then
  /usr/bin/codesign --verify --strict --all-architectures -R '=identifier "flyenv-helper" and anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] and certificate leaf[field.1.2.840.113635.100.6.1.13] and certificate leaf[subject.OU] = "956BZQ2F2P"' "$stage/flyenv-helper" || signature
else
  # The debug binary embeds the digest at compile time. Recheck the private
  # copy after authorization, before running any installer command.
  [ "${#6}" = 64 ] || signature
  [ "$(/usr/bin/shasum -a 256 "$stage/flyenv-helper" | /usr/bin/cut -d' ' -f1)" = "$6" ] || signature
  /usr/bin/codesign --verify --strict -R '=identifier "flyenv-helper"' "$stage/flyenv-helper" || signature
fi
/bin/sh "$stage/install.sh" "$stage/flyenv-helper" "$stage/com.flyenv.helper.plist" "$2" "$3"
