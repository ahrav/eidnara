#!/usr/bin/env bash
set -uo pipefail
export PATH=/opt/node/line-24/bin:$PATH
S=$(cat ~/research/outside/scratch-path); H=$S/h; SN=$S/snap
rm -rf "$H"; cp -a "$SN/after" "$H"; rm -rf "$H/data/eidnara"; cp -a "$SN/c1-night/data/eidnara" "$H/data/"
cd ~/research/outside && bun redo.ts > "$S/redo.log" 2>&1
echo "redo done $(date -u +%T)"
