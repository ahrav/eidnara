#!/bin/bash
# Seat h307, wave 8: one long session whose window fills by its own size (the meter states each request's bytes by
# four), clean and under the silent connection, the reset and (Pi) the missing route, past the usable part of the
# window and past the model's limit. The daemon is the prototypes' build with no variable set.
cd /data/tsw/checkout || exit 1
EXTRA='{"memory":{"injection_budget_tokens":2000}}'
LONG=(--long 30 --natural --config-extra "$EXTRA" --think-ms 5000 --recover-ms 120000 --turn-cap-ms 150000)
port=28400
next() { port=$((port + 10)); }
for h in pi opencode; do
  p=pi; [ "$h" = opencode ] && p=oc
  outside-h307/launch.sh $h $p-long-clean $port "${LONG[@]}"; next
  for k in silent cut noroute; do
    outside-h307/launch.sh $h $p-long-$k $port "${LONG[@]}" --state $k; next
  done
done
date -u
