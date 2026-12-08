#!/bin/sh
set -eu
umask 077
probe=$(mktemp -d)
trap 'rm -rf "$probe"' EXIT
nsh init "$probe/ui" --template ts --name "FlyEnv Plugin Probe"
nsh keygen "$probe/root"
nsh keygen "$probe/release"
nsh certify --root "$probe/root.secret" --key "$probe/release.pub" --apps com.flyenv.probe -o "$probe/cert"
nsh publish "$probe/ui" --id com.flyenv.probe --key "$probe/release.secret" --cert "$probe/cert" -o "$probe/ui.nshpkg"
nsh verify "$probe/ui.nshpkg" --root "$probe/root.pub"
nsh keygen "$probe/untrusted"
if nsh verify "$probe/ui.nshpkg" --root "$probe/untrusted.pub"; then
  echo "Unexpectedly accepted another root" >&2
  exit 1
fi
echo "Trusted and untrusted root checks passed."
