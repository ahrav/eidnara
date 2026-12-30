#!/usr/bin/env bash
# The resume of both long sessions, three times more with no return and three times more behind the return of the older store.
set -uo pipefail
export PATH=/opt/node/line-24/bin:$PATH
S=$(cat ~/research/outside/scratch-path); H=$S/h; SN=$S/snap
cd ~/research/outside
for round in 2 3 4; do
  rm -rf "$H"; cp -a "$SN/long-after" "$H"
  bun long.ts resume "control-$round" 2>&1 | grep -E 'control|NOT READ'
  rm -rf "$H"; cp -a "$SN/long-after" "$H"; rm -rf "$H/data/eidnara/context"; cp -a "$SN/long-context" "$H/data/eidnara/context"
  bun long.ts resume "returned-$round" 2>&1 | grep -E 'returned|NOT READ'
done
echo "long-again done $(date -u +%T)"
