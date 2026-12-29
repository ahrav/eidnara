#!/bin/bash
# flake.sh NAME BINARY CRATE_DIR RUNS THREADS FILTER: runs a filter of the daemon's unit tests RUNS times and counts what failed.
NAME=$1; BIN=$2; DIR=$3; RUNS=$4; THREADS=$5; FILTER=$6
cd "$DIR" || exit 1
OUT=/data/tsw/tmp/h255.7hgr0P/flake-$NAME
mkdir -p "$OUT"
for i in $(seq 1 "$RUNS"); do
  "$BIN" --test-threads "$THREADS" "$FILTER" > "$OUT/run-$i.log" 2>&1
  echo "$i: $(grep -E '^test result' "$OUT/run-$i.log" | cut -c1-80) $(grep -E '^test .* FAILED' "$OUT/run-$i.log" | sed 's/^test //; s/ \.\.\. FAILED//' | tr '\n' ' ')" >> "$OUT/summary.txt"
done
echo done >> "$OUT/summary.txt"
