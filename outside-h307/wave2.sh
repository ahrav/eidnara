#!/bin/bash
# Seat h307, wave 2: the quiet return (nobody types once the day stops, the network comes back, nobody types for ten
# minutes, then one message), on the default branch's daemon and on the prototype's (a drain by a timer in the plugins,
# a probe of a resting queue in the daemon), and controls of the whole day with the prototype's bundle.
cd /data/tsw/checkout || exit 1
S=$(cat "$HOME/research/outside/scratch-path.txt")
EXTRA='{"memory_reviewer":{"enabled":true},"memory":{"injection_budget_tokens":2000}}'
QUIET=(--train --quiet --config-extra "$EXTRA" --think-ms 8000 --wait-ms 30000 --recover-ms 120000 --turn-cap-ms 120000 --quiet-outage-ms 120000 --quiet-ms 600000)
DAY=(--train --review --config-extra "$EXTRA" --think-ms 8000 --wait-ms 30000 --recover-ms 240000 --turn-cap-ms 120000)
port=45000
next() { port=$((port + 10)); }
for h in pi opencode; do
  p=pi; [ "$h" = opencode ] && p=oc
  states="cut silent portal"; [ "$h" = opencode ] && states="cut silent portal noname noroute"
  for k in none $states; do
    st=(--state $k); [ "$k" = none ] && st=()
    outside-h307/launch.sh $h $p-q-$k-tip $port "${QUIET[@]}" "${st[@]}" --fixture "$S/fixture-tip"; next
    EIDNARA_H307_DRAIN_AGAIN_MS=30000 EIDNARA_H307_PROBE_MS=60000 outside-h307/launch.sh $h $p-q-$k-proto $port "${QUIET[@]}" "${st[@]}" --fixture "$S/fixture-proto"; next
  done
  # The whole day: clean with the new bundle and its switch off on the default branch's daemon (against wave 1's clean
  # runs), clean with the prototype on, and under the reset with the prototype on.
  outside-h307/launch.sh $h $p-c3 $port "${DAY[@]}" --fixture "$S/fixture-tip"; next
  EIDNARA_H307_DRAIN_AGAIN_MS=30000 EIDNARA_H307_PROBE_MS=60000 outside-h307/launch.sh $h $p-c-proto $port "${DAY[@]}" --fixture "$S/fixture-proto"; next
  EIDNARA_H307_DRAIN_AGAIN_MS=30000 EIDNARA_H307_PROBE_MS=60000 outside-h307/launch.sh $h $p-cut-proto $port "${DAY[@]}" --state cut --fixture "$S/fixture-proto"; next
done
date -u
