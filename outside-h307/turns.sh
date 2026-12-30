#!/bin/bash
# Seat h307: the typed turns inside the outage of each run, from the driver's log: how many, how many over 1 s, the
# median, the longest, and all of them together. Usage: outside-h307/turns.sh <runs-dir> <run> ...
dir=$1; shift
for r in "$@"; do
  on=$(jq -r 'select(.mark=="state-on" or .mark=="outage-begins") | .at' "$dir/$r/marks.jsonl" | head -n 1)
  off=$(jq -r 'select(.mark=="state-off" or .mark=="network-back") | .at' "$dir/$r/marks.jsonl" | head -n 1)
  printf "%-14s " "$r"
  grep ' turn ' "$dir/$r/driver.out" | awk -v on="$on" -v off="$off" '{ t=$2; if (t >= on && (off == "" || t < off)) { for(i=1;i<=NF;i++) if ($i=="ms") { v=$(i-1)+0; n++; s+=v; a[n]=v; if (v>1000) c++; if (v>m) m=v } } } END { asort(a); printf "turns=%d over1s=%d median=%dms longest=%dms together=%.1fs\n", n, c+0, a[int((n+1)/2)], m, s/1000 }'
done
