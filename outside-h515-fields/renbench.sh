#!/usr/bin/env bash
# seat h515: renbench.sh <workspace> <dir> <rounds>: the wall time of the operator's rename, in milliseconds, for a folder that is
# renamed to <dir>-x and back <rounds> times; each act is a real one (the name that it takes was retired by the act before).
. /data/tsw/tmp/h515.PBlvGe/env.sh
ws=$1; a=$2; b="$2-x"; n=$3
one() { local t0 t1; t0=$(date +%s%N); host workspace rename --workspace "$ws" --from "$1" --to "$2" --operator bench > "$S/renbench.last" 2>&1; rc=$?; t1=$(date +%s%N); echo "$(( (t1 - t0) / 1000 )) $rc $(head -1 "$S/renbench.last" | jq -r '[.state,.memories,.retired]|join(",")' 2>/dev/null)"; }
for i in $(seq 1 "$n"); do mv "$a" "$b"; one "$a" "$b"; mv "$b" "$a"; one "$b" "$a"; done > "$S/renbench-$ws.txt"
awk '{print $1}' "$S/renbench-$ws.txt" | sort -n | awk -v ws="$ws" -v last="$(tail -1 "$S/renbench-$ws.txt" | cut -d' ' -f2-)" '{a[NR]=$1} END{printf "%s: n=%d acts, wall time of one act: min=%.1f median=%.1f p90=%.1f max=%.1f ms; the last act: exit and line %s\n", ws, NR, a[1]/1000, a[int((NR+1)/2)]/1000, a[int(NR*0.9)]/1000, a[NR]/1000, last}'
