#!/bin/sh
# The NSH debug runner and archive use the Darwin target in FlyEnv's build.sh.
# Run inside helper-go. Signing stays with the caller.
set -eu
case "$1" in
  arm64) arch=arm64 ;;
  amd64) arch=x86_64 ;;
  *) echo "Unsupported macOS helper architecture" >&2; exit 1 ;;
esac
sdk=$(/usr/bin/xcrun --sdk macosx --show-sdk-path)
clang=$(/usr/bin/xcrun --find clang)
export GOOS=darwin GOARCH="$1" CGO_ENABLED=1 MACOSX_DEPLOYMENT_TARGET=12.0
export CC="\"$clang\""
export CGO_CFLAGS="-arch $arch -isysroot \"$sdk\" -mmacosx-version-min=$MACOSX_DEPLOYMENT_TARGET"
export CGO_LDFLAGS="$CGO_CFLAGS"
exec go build -mod=readonly -trimpath -o "$2" .
