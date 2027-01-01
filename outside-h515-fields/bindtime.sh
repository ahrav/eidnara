#!/usr/bin/env bash
# seat h515 (after bindtime.sh of the seat h458): bindtime.sh <count> '<bind json>': the duration_us of the gateway's line of each of <count> bound Binds, one gateway each
. /data/tsw/tmp/h515.PBlvGe/env.sh
n=$1; bind=$2
for i in $(seq 1 "$n"); do
  printf '%s\n' "$bind" | "$prog" gateway 2>&1 >/dev/null | grep '"outcome":"bound"' | jq -r .duration_us
done | sort -n | awk '{a[NR]=$1} END{printf "n=%d min=%d median=%d p90=%d max=%d (microseconds)\n", NR, a[1], a[int((NR+1)/2)], a[int(NR*0.9)], a[NR]}'
