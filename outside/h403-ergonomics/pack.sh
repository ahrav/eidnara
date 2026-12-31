#!/bin/sh
# Seat h403: copy a cell's small records from the scratch into this tree. The launcher (it holds the stage's made-up
# keys), the process ids, the supplier's dumps and the raw event streams stay behind.
#   RUNS=<dir> outside/h403-ergonomics/pack.sh
set -u
here=outside/h403-ergonomics
for d in "$RUNS"/pi-* "$RUNS"/oc-* "$RUNS"/void-*; do
    [ -d "$d" ] || continue
    name=$(basename "$d")
    case "$name" in *-probe) continue ;; esac
    mkdir -p "$here/runs/$name"
    for f in "$d"/timeline.txt "$d"/meter.jsonl "$d"/meter.tsv "$d"/act-time.txt "$d"/where.json "$d"/*.jsonl \
        "$d"/stats-*.json "$d"/state-*.json "$d"/status-*.txt "$d"/books-* "$d"/ledger-*.json "$d"/sessions-*.json \
        "$d"/exit-run*.json "$d"/store-jobs.txt "$d"/global-session-events.txt "$d"/aug-code.txt "$d"/bg-code.txt \
        "$d"/bg-answer.json "$d"/aborted.txt "$d"/messages-later.json "$d"/*.out "$d"/*.err; do
        [ -f "$f" ] && cp "$f" "$here/runs/$name/"
    done
    # What OpenCode's event stream of all directories said of sessions and in toasts, without the rest.
    if [ -f "$d/global-event.sse" ]; then
        grep -o '"type":"tui.toast.show".\{0,400\}' "$d/global-event.sse" | cut -c1-420 > "$here/runs/$name/toasts.txt"
        grep -o '"type":"session.error".\{0,300\}' "$d/global-event.sse" | cut -c1-320 > "$here/runs/$name/session-errors.txt"
    fi
done
du -sh "$here/runs"
