#!/bin/bash
# Seat h307, wave 3: the whole day again with the second prototype (a pass does not wait again behind a running summary
# for 60 s once a wait of its session ran out), clean and under the silent connection, the reset and the 90 s proxy.
# The same day on the default branch is wave 1.
cd /data/tsw/checkout || exit 1
S=$(cat "$HOME/research/outside/scratch-path.txt")
EXTRA='{"memory_reviewer":{"enabled":true},"memory":{"injection_budget_tokens":2000}}'
DAY=(--train --review --config-extra "$EXTRA" --think-ms 8000 --wait-ms 30000 --recover-ms 240000 --turn-cap-ms 120000)
port=46000
next() { port=$((port + 10)); }
for h in pi opencode; do
  p=pi; [ "$h" = opencode ] && p=oc
  EIDNARA_H307_WAIT_REST_MS=60000 outside-h307/launch.sh $h $p-c-w $port "${DAY[@]}" --fixture "$S/fixture-proto2"; next
  for k in silent cut delay90; do
    EIDNARA_H307_WAIT_REST_MS=60000 outside-h307/launch.sh $h $p-$k-w $port "${DAY[@]}" --state $k --fixture "$S/fixture-proto2"; next
  done
done
date -u
