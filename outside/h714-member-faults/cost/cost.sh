#!/bin/bash
# seat h714: what a refused line costs a gateway, read off the gateway's own log: the duration_us of each of the
# equal lines of one file, served by one gateway that is bound to nothing.
# usage: cost.sh <eidnara-host> <file of lines> <name of the run>
host=$1; lines=$2; run=$3
"$host" gateway < "$lines" > "$run.out" 2> "$run.err"
answered=$(grep -c '"refusal":"malformed_request"' "$run.out")
jq -r 'select(.event == "answered") | .duration_us' "$run.err" | sort -n |
  awk -v run="$run" -v answered="$answered" '{ v[NR] = $1 } END { printf "%s\trefused %d\tlines %d\tmin %d\tp10 %d\tmedian %d\tp90 %d\tmax %d\n", run, answered, NR, v[1], v[int(NR * 0.1) + 1], v[int(NR * 0.5) + 1], v[int(NR * 0.9) + 1], v[NR] }'
jq -c 'select(.event == "answered") | .fault' "$run.err" | sort | uniq -c | sed "s|^|$run\tfault |"
rm -f "$run.out"
