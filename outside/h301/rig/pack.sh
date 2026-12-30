#!/bin/sh
# Seat h301: packs the records of the runs for the branch: per cell the request rows, the turns, what the person was
# shown, the summary, the driver's log and the count of summaries begun; the plugin's log and one whole request for
# the cells that a finding quotes. The unpacked runs with every log stand under ~/research/outside/h301/runs.
#   sh outside/h301/rig/pack.sh <runs dir> <target dir> <run> [<run> ...]
src="$1"; dst="$2"; shift 2
for run in "$@"; do
  for dir in "$src/$run"/*/; do
    [ -L "${dir%/}" ] && continue
    cell=$(basename "$dir")
    [ -f "$dir/summary.json" ] || continue
    out="$dst/$run/$cell"
    mkdir -p "$out"
    gzip -9 -c "$dir/requests.jsonl" > "$out/requests.jsonl.gz"
    [ -f "$dir/ui.jsonl" ] && gzip -9 -c "$dir/ui.jsonl" > "$out/ui.jsonl.gz"
    cp "$dir/turns.jsonl" "$dir/summary.json" "$dir/driver.log" "$out/"
    if [ -f "$dir/plugin.log" ]; then
      printf '{"summariesBegun":%s}\n' "$(grep -c '"summary_begun":true' "$dir/plugin.log")" > "$out/plugin-counts.json"
    fi
  done
done
