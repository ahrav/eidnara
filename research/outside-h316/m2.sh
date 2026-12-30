#!/usr/bin/env bash
set -uo pipefail
export PATH=/opt/node/line-24/bin:$PATH
S=$(cat ~/research/outside/scratch-path); H=$S/h; SN=$S/snap
rm -rf "$H"; cp -a "$SN/c1-night" "$H"
cd ~/research/outside && bun m2.ts > "$S/m2.log" 2>&1
rm -rf "$SN/m2-after"; cp -a "$H" "$SN/m2-after"
echo "m2 done $(date -u +%T)"
