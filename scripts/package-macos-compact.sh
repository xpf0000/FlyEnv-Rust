#!/bin/sh
# Local macOS archive. Developer ID signing and Apple submission stay separate.
set -eu
cd "$(dirname "$0")/.."
out=${1:-dist/compact}
python=$(command -v python3)

# Keep host-only SDKs out of the distributable. A Developer ID app cannot
# depend on this build machine's MacPorts or Homebrew libraries.
empty_pc=$(mktemp -d)
trap 'rmdir "$empty_pc"' EXIT
export PKG_CONFIG_LIBDIR="$empty_pc"
unset PKG_CONFIG_PATH LIBRARY_PATH CPATH C_INCLUDE_PATH CPLUS_INCLUDE_PATH
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/usr/bin:/bin:/usr/sbin:/sbin:$PATH"

# NSH uses runner, the separately built plugin worker uses release.
# Retain unwinding for the application's catch_unwind boundaries.
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export CARGO_PROFILE_RUNNER_OPT_LEVEL=z CARGO_PROFILE_RUNNER_STRIP=symbols
export CARGO_PROFILE_RUNNER_LTO=fat CARGO_PROFILE_RUNNER_CODEGEN_UNITS=1
export CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_STRIP=symbols
export CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
export GOFLAGS="${GOFLAGS:+$GOFLAGS }-ldflags=-s"

nsh package --target macos --out "$out"
"$python" -B scripts/archive-macos.py --dist "$out"
