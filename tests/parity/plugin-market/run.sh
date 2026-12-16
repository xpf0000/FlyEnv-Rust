#!/bin/sh
set -eu
here=$(dirname "$0")
evidence="$PWD/docs/v1/evidence/macos/original/plugin-market"
node "$here/controller.cjs"
python3 -B "$here/probe.py" --repo "$PWD" --screenshots-dir "$evidence/shots"
python3 -B "$evidence/verify.py"
