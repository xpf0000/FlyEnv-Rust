#!/bin/sh
set -eu
here=$(dirname "$0")
python3 -B "$here/cliproxyapi-probe.py" --repo "$PWD" --screenshots-dir "$here/shots"
python3 -B "$here/verify.py"
