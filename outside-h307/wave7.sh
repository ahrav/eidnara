#!/bin/bash
# Seat h307, wave 7: wave 1's twelve state cells a second time on the default branch's daemon, for the spread between
# two runs of a cell.
cd /data/tsw/checkout || exit 1
S=$(cat "$HOME/research/outside/scratch-path.txt")
EXTRA='{"memory_reviewer":{"enabled":true},"memory":{"injection_budget_tokens":2000}}'
DAY=(--train --review --config-extra "$EXTRA" --think-ms 8000 --wait-ms 30000 --recover-ms 240000 --turn-cap-ms 120000)
port=30000
next() { port=$((port + 10)); }
for h in pi opencode; do
  p=pi; [ "$h" = opencode ] && p=oc
  for k in noroute noname silent portal cut delay90; do
    outside-h307/launch.sh $h $p-$k-r2 $port "${DAY[@]}" --state $k --fixture "$S/fixture-tip"; next
  done
done
date -u
