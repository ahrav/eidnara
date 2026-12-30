#!/bin/bash
# Seat h297: copy the records of each finished run to ~/research/outside/runs/<run>, the large ones packed.
# A run is finished once its `done` file stands. The data roots are gone by then (run-one.sh removes them).
S=/data/tsw/tmp/h297.dUkrDc
D=$HOME/research/outside/runs
mkdir -p "$D"
n=0
for done in "$S"/runs/*/done; do
  r=$(basename "$(dirname "$done")")
  src=$S/runs/$r
  [ -f "$D/$r/done" ] && continue
  mkdir -p "$D/$r"
  for f in driver.log turns.json control.json done; do [ -f "$src/$f" ] && cp "$src/$f" "$D/$r/"; done
  for f in meter.jsonl plan.json host-last.log ledger-end.json ledger-recovered.json ledger-day-end.json stderr-A1.txt harness-stderr.txt; do
    [ -f "$src/$f" ] && gzip -c "$src/$f" > "$D/$r/$f.gz"
  done
  # The notices without the footer's and the session's state changes, which are thousands of equal lines.
  [ -f "$src/notices.jsonl" ] && grep -v -E '"method":"setStatus"|"type":"session.status","properties":\{"sessionID":"[^"]*","status":\{"type":"(busy|idle)"' "$src/notices.jsonl" | gzip -c > "$D/$r/notices.jsonl.gz"
  n=$((n + 1))
done
echo "archived $n runs; $(ls "$D" | wc -l) stand in $D ($(du -sh "$D" | cut -f1))"
