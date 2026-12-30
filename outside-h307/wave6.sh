#!/bin/bash
# Seat h307, wave 6: wave 1's table again with the three prototypes on together (the drain's timer and the queue's
# probe, the rest behind a wait that ran out, no answer as the provider's), and wave 2's quiet return once more with
# the first prototype (a second run of each cell).
cd /data/tsw/checkout || exit 1
S=$(cat "$HOME/research/outside/scratch-path.txt")
EXTRA='{"memory_reviewer":{"enabled":true},"memory":{"injection_budget_tokens":2000}}'
DAY=(--train --review --config-extra "$EXTRA" --think-ms 8000 --wait-ms 30000 --recover-ms 240000 --turn-cap-ms 120000)
QUIET=(--train --quiet --config-extra "$EXTRA" --think-ms 8000 --wait-ms 30000 --recover-ms 120000 --turn-cap-ms 120000 --quiet-outage-ms 120000 --quiet-ms 600000)
export EIDNARA_H307_DRAIN_AGAIN_MS=30000 EIDNARA_H307_PROBE_MS=60000
port=29000
next() { port=$((port + 10)); }
for h in pi opencode; do
  p=pi; [ "$h" = opencode ] && p=oc
  for k in noroute noname silent portal cut delay90; do
    EIDNARA_H307_WAIT_REST_MS=60000 EIDNARA_H307_NO_ANSWER_IS_PROVIDER=1 outside-h307/launch.sh $h $p-$k-all $port "${DAY[@]}" --state $k --fixture "$S/fixture-proto2"; next
  done
  EIDNARA_H307_WAIT_REST_MS=60000 EIDNARA_H307_NO_ANSWER_IS_PROVIDER=1 outside-h307/launch.sh $h $p-c-all $port "${DAY[@]}" --fixture "$S/fixture-proto2"; next
  states="cut silent portal"; [ "$h" = opencode ] && states="cut silent portal noname noroute"
  for k in $states; do
    outside-h307/launch.sh $h $p-q-$k-proto2 $port "${QUIET[@]}" --state $k --fixture "$S/fixture-proto"; next
  done
done
date -u
