#!/bin/bash
# Seat h297, wave 3: the prototype's build (one breaker at the supervisor) on the clean day, on four refusals of the
# product's own calls, and on the hour.
cd /data/tsw/checkout || exit 1
REV='{"memory_reviewer":{"enabled":true}}'
FIX=/data/tsw/tmp/h297.dUkrDc/fixture-proto
COMMON=(--day100 --review --config-extra "$REV" --fixture "$FIX")
port=44000
next() { port=$((port + 10)); }
for h in pi opencode; do
  p=pi; [ "$h" = opencode ] && p=oc
  for n in b1 b2; do outside-h297/launch.sh $h $p-p-$n $port "${COMMON[@]}" --think-ms 1500; next; done
  for k in 429 503 401 stall; do
    outside-h297/launch.sh $h $p-p-$k $port "${COMMON[@]}" --think-ms 1500 --wait-ms 20000 --refuse-kind $k --refuse-scope own; next
  done
  outside-h297/launch.sh $h $p-p-429ra $port "${COMMON[@]}" --think-ms 1500 --wait-ms 20000 --refuse-kind 429ra --retry-after 30 --refuse-scope own; next
  outside-h297/launch.sh $h $p-p-5031m $port "${COMMON[@]}" --think-ms 1500 --wait-ms 20000 --refuse-kind 503 --refuse-scope own --refuse-for-ms 60000; next
  outside-h297/launch.sh $h $p-p-h-503 $port "${COMMON[@]}" --think-ms 33000 --wait-ms 20000 --idle-ms 150000 --refuse-kind 503 --refuse-scope own --refuse-for-ms 3600000; next
done
date -u
