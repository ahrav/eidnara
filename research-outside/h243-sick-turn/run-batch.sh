#!/bin/bash
# Seat h243: runs cells of the rig side by side, each begun STAGGER seconds behind the one before it.
# usage: run-batch.sh <out dir> <harness:state>...
export PATH=/opt/node/line-24/bin:$PATH
out=$1; shift
mkdir -p "$out"
cd "$(dirname "$0")/../.." || exit 1
n=0
for cell in "$@"; do
  harness=${cell%%:*}; state=${cell##*:}
  (
    sleep $((n * ${STAGGER:-3}))
    timeout "${CELL_LIMIT:-2700}" bun research-outside/h243-sick-turn/rig.ts "$harness" "$state" "$out/$harness-$state.json" > "$out/$harness-$state.log" 2>&1
    echo "$cell ended with $? at $(date -u +%H:%M:%S)"
  ) &
  n=$((n + 1))
done
wait
echo BATCH-DONE
