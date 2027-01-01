#!/usr/bin/env bash
# seat h515: showbench.sh <workspace> <dir> <count>: the wall time of `workspace show` for a project, in milliseconds
. /data/tsw/tmp/h515.PBlvGe/env.sh
for i in $(seq 1 "$3"); do t0=$(date +%s%N); host workspace show --workspace "$1" --directory "$2" > /dev/null 2>&1; t1=$(date +%s%N); echo $(( (t1 - t0) / 1000 )); done | sort -n | awk -v ws="$1" '{a[NR]=$1} END{printf "%s: n=%d, wall time of one workspace show: min=%.1f median=%.1f p90=%.1f max=%.1f ms\n", ws, NR, a[1]/1000, a[int((NR+1)/2)]/1000, a[int(NR*0.9)]/1000, a[NR]/1000}'
