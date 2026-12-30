#!/bin/bash
# Seat h307, wave 5: typed in Pi inside the outage, asked in OpenCode behind the return. One daemon, one project, Pi
# typing and a fresh OpenCode session asked at home, 120 s and 180 s behind the network's return with nobody typing
# in Pi, and behind Pi's one message; on the default branch's daemon and with the first prototype.
cd /data/tsw/checkout || exit 1
S=$(cat "$HOME/research/outside/scratch-path.txt")
EXTRA='{"memory":{"injection_budget_tokens":2000}}'
CROSS=(--train --quiet --cross --config-extra "$EXTRA" --think-ms 8000 --wait-ms 30000 --recover-ms 60000 --turn-cap-ms 120000 --quiet-outage-ms 60000 --quiet-ms 120000)
port=28200
next() { port=$((port + 10)); }
for k in cut portal silent; do
  outside-h307/launch.sh pi x-$k-tip $port "${CROSS[@]}" --state $k --fixture "$S/fixture-tip"; next
  EIDNARA_H307_DRAIN_AGAIN_MS=30000 EIDNARA_H307_PROBE_MS=60000 outside-h307/launch.sh pi x-$k-proto $port "${CROSS[@]}" --state $k --fixture "$S/fixture-proto"; next
done
outside-h307/launch.sh pi x-none-tip $port "${CROSS[@]}" --fixture "$S/fixture-tip"; next
date -u
