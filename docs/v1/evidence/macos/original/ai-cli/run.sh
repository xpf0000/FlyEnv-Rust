#!/bin/sh
set -eu
here=$(dirname "$0")
python3 -B "$here/ai-probe.py" --repo "$PWD" --screenshots-dir "$here/shots"
