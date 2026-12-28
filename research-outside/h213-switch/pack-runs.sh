#!/bin/sh
# Seat h213: packs the evidence of a runs directory into the branch's tree: for each cell its summary, the driver's
# log, and the model's, the turns' and the person's lines packed with gzip. The request bodies and the other logs
# stay on the seat's host under ~/research/outside/h213/.
#   sh research-outside/h213-switch/pack-runs.sh <runs dir on the host> <directory in the tree>
from="$1"; to="$2"
for cell in "$from"/*/; do
  name="$(basename "$cell")"
  [ -f "$cell/summary.json" ] || continue
  mkdir -p "$to/$name"
  cp "$cell/summary.json" "$cell/driver.log" "$to/$name/"
  for file in requests.jsonl turns.jsonl ui.jsonl; do
    [ -f "$cell/$file" ] && gzip -9 -n -c "$cell/$file" > "$to/$name/$file.gz"
  done
done
