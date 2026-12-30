#!/usr/bin/env bash
# Random printable texts in every transient place of the turn (the three results, the copy beside one, the answer and
# its reasoning), each run against the control: which keys ever differ (outside seat h362).
# usage: H362_BIN=<test binary> H362_OUT=<directory> random.sh HARNESS RUNS
set -euo pipefail
h=$1; runs=$2
run=~/research/outside/h362/run.sh
S=$(cat ~/research/outside/scratch-path.txt); OUT=${H362_OUT:-$S/out}
L='["vault"]'
for n in 1 2 3 4 5; do $run $h-RA$n $h "$L" "amber lantern folds seven quiet maps" "copper kettle hums beside the north stair" "granite whistle borrows a slow umbrella" "hollow comet paints the winter ladder" true "The vault holds nine coins, the ledger agrees." "I weigh the two counts against each other."; done
text() { head -c 4096 /dev/urandom | LC_ALL=C tr -dc ' -~' | head -c "$1" || true; }
mkdir -p "$OUT"; : > "$OUT/$h-random.texts"
for n in $(seq 1 "$runs"); do
  a=$(text 36); b=$(text 41); c=$(text 39); d=$(text 37); e=$(text 46); f=$(text 42)
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$n" "$a" "$b" "$c" "$d" "$e" "$f" >> "$OUT/$h-random.texts"
  $run $h-RR$n $h "$L" "$a" "$b" "$c" "$d" true "$e" "$f"
done
cd "$OUT"; export LC_ALL=C
for f in $h-RA*.tsv $h-RR*.tsv; do ~/research/outside/h362/norm.sh "$f" > "${f%.tsv}.set"; done
~/research/outside/h362/mask.sh $h-RA[1-5].set > $h-RA.mask
for n in $(seq 1 "$runs"); do
  ~/research/outside/h362/flows.sh $h-RA1.set $h-RR$n.set $h-RA.mask | cut -f1 | sed -E 's/\/[0-9]+/\/N/g; s/^.*(store\.db|kernel\.sqlite)://' | sort -u
done | sort | uniq -c | sort -rn > $h-random.keys
echo "$h: $runs random runs against the control; keys that differed, with the count of runs:"; cat $h-random.keys
