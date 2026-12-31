#!/bin/sh
# Seat h446: copy a cell's small records from the scratch into this tree. The launcher (it holds the stage's made-up
# keys), the process ids, the supplier's dumps, the raw event streams and the daemon's last logs stay behind.
#   RUNS=<dir> outside/h446-usability/pack.sh
set -u
here=outside/h446-usability
for d in "$RUNS"/pi-* "$RUNS"/oc-* "$RUNS"/void-*; do
    [ -d "$d" ] || continue
    name=$(basename "$d")
    case "$name" in *-probe) continue ;; esac
    [ -f "$d/timeline.txt" ] || continue
    mkdir -p "$here/runs/$name"
    for f in "$d"/timeline.txt "$d"/meter.jsonl "$d"/meter.tsv "$d"/own.tsv "$d"/where.json "$d"/control.json \
        "$d"/rpc.jsonl "$d"/notices.txt "$d"/toasts.txt "$d"/session-errors.txt "$d"/stats-*.json "$d"/status-*.txt \
        "$d"/books-* "$d"/ledger-*.json "$d"/sessions.json "$d"/host-end.log "$d"/screen-*.txt; do
        [ -f "$f" ] && cp "$f" "$here/runs/$name/"
    done
done
du -sh "$here/runs"
