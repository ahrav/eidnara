#!/bin/bash
# Seat h297, wave 1: the clean day twice, nine refusals of the product's own calls, and the hour, for Pi and OpenCode.
cd /data/tsw/checkout || exit 1
REV='{"memory_reviewer":{"enabled":true}}'
COMMON=(--day100 --review --config-extra "$REV")
port=42000
next() { port=$((port + 10)); }
for h in pi opencode; do
  p=${h:0:2}; [ "$h" = opencode ] && p=oc
  for n in b3 b4; do outside-h297/launch.sh $h $p-$n $port "${COMMON[@]}" --think-ms 1500; next; done
  for k in 429 503 401 404 quota stall nojson; do
    outside-h297/launch.sh $h $p-$k $port "${COMMON[@]}" --think-ms 1500 --wait-ms 20000 --refuse-kind $k --refuse-scope own; next
  done
  outside-h297/launch.sh $h $p-429ra $port "${COMMON[@]}" --think-ms 1500 --wait-ms 20000 --refuse-kind 429ra --retry-after 30 --refuse-scope own; next
  outside-h297/launch.sh $h $p-5031m $port "${COMMON[@]}" --think-ms 1500 --wait-ms 20000 --refuse-kind 503 --refuse-scope own --refuse-for-ms 60000; next
  outside-h297/launch.sh $h $p-h-clean $port "${COMMON[@]}" --think-ms 33000 --wait-ms 20000 --idle-ms 150000; next
  outside-h297/launch.sh $h $p-h-503 $port "${COMMON[@]}" --think-ms 33000 --wait-ms 20000 --idle-ms 150000 --refuse-kind 503 --refuse-scope own --refuse-for-ms 3600000; next
done
date -u
