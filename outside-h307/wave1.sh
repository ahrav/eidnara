#!/bin/bash
# Seat h307, wave 1: the day on the train, clean twice and under each of the six states, for Pi and OpenCode.
cd /data/tsw/checkout || exit 1
EXTRA='{"memory_reviewer":{"enabled":true},"memory":{"injection_budget_tokens":2000}}'
COMMON=(--train --review --config-extra "$EXTRA" --think-ms 8000 --wait-ms 30000 --recover-ms 240000 --turn-cap-ms 120000)
port=44000
next() { port=$((port + 10)); }
for h in pi opencode; do
  p=pi; [ "$h" = opencode ] && p=oc
  for n in c1 c2; do outside-h307/launch.sh $h $p-$n $port "${COMMON[@]}"; next; done
  for k in noroute noname silent portal cut delay90; do
    outside-h307/launch.sh $h $p-$k $port "${COMMON[@]}" --state $k; next
  done
done
date -u
