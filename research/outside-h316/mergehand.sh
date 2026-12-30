#!/usr/bin/env bash
set -uo pipefail
export PATH=/opt/node/line-24/bin:$PATH
S=$(cat ~/research/outside/scratch-path); H=$S/h; SN=$S/snap
rm -rf "$H"; cp -a "$SN/after" "$H"
cd ~/research/outside && bun mergehand.ts > "$S/mergehand.log" 2>&1
echo "mergehand done $(date -u +%T)"
