#!/bin/bash
# bulk.sh: plays the five kinds of history side by side, each on a daemon and a data root of its own.
#   bulk.sh <tag> <first seed> <count of nokill3> <kill3> <repeat3> <one> <onekill> [<wide3> <widekill3>]
# The histories go to $H313_SCRATCH/<tag>/, one log a kind beside them. Each data root is removed when its kind is done.
set -u
tag=$1; seed=$2
S=${H313_SCRATCH:?names the scratch directory of the seat}
RIG=$(cd "$(dirname "$0")" && pwd)
export PATH=/opt/node/line-24/bin:$PATH
mkdir -p "$S/$tag"
n=0
for pair in "nokill3 $3" "kill3 $4" "repeat3 $5" "one $6" "onekill $7" "wide3 ${8:-0}" "widekill3 ${9:-0}"; do
  set -- $pair
  kind=$1; count=$2
  n=$((n + 1))
  [ "$count" -gt 0 ] || continue
  (
    cd "$RIG" && bun run.ts --kind "$kind" --seed $((seed + n * 100000)) --count "$count" --root "d-$tag-$kind" --out "$S/$tag" > "$S/$tag/$kind.log" 2>&1
    rm -rf "$S/d-$tag-$kind" "$S/d-$tag-$kind.err"
  ) &
done
wait
grep -c '^history' "$S/$tag"/*.log
grep -h 'FAILED' "$S/$tag"/*.log | head -5
