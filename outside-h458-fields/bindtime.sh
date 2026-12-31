#!/usr/bin/env bash
# seat h458: bindtime.sh <program> <count> '<bind json>': the duration_us of the gateway's line of each of <count> bound Binds, one gateway each
prog=$1; n=$2; bind=$3
for i in $(seq 1 "$n"); do
  printf '%s\n' "$bind" | "$prog" gateway 2>&1 >/dev/null | grep '"outcome":"bound"' | jq -r .duration_us
done | sort -n | awk '{a[NR]=$1} END{printf "n=%d min=%d median=%d p90=%d max=%d (microseconds)\n", NR, a[1], a[int((NR+1)/2)], a[int(NR*0.9)], a[NR]}'
