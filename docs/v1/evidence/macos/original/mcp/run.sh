#!/bin/sh
set -eu
here=$(dirname "$0")
python3 -B "$here/mcp-probe.py" --repo "$PWD" --screenshots-dir "$here/shots"
node "$here/mcp-approval.cjs"
python3 -B "$here/verify.py"
