#!/bin/sh
set -eu
here=$(dirname "$0")
python3 -B "$here/n8n-probe.py" --repo "$PWD" --screenshots-dir "$here/shots"
