#!/bin/sh
# Seat h280: the small records of the finished cells, copied to a tree that is committed.
#   RUNS=<dir> outside-h280/pack.sh <destination>/runs
set -u
dest=$1
mkdir -p "$dest"
for d in "$RUNS"/*/; do
    c=$(basename "$d")
    grep -q "^down" "$d/timeline.txt" 2>/dev/null || continue
    mkdir -p "$dest/$c"
    for f in timeline.txt act-time.txt meter.jsonl sessions-before.json sessions-later.json processes-after-3s.txt processes-settled.txt left-processes.txt; do
        [ -f "$d/$f" ] && cp "$d/$f" "$dest/$c/$f"
    done
    # A screen is kept without the filler words of the lead-up turns and without trailing blanks: in OpenCode the sidebar then stands further left.
    for f in "$d"/screen-*.txt; do [ -f "$f" ] && sed "s/ballast words //g; s/ballast words\$//; s/^\( *┃\{0,1\} *\)words /\1/; s/ ballast\$//; s/[[:space:]]*\$//" "$f" | cat -s > "$dest/$c/$(basename "$f")"; done
    for l in settled later; do
        [ -f "$d/ledger-$l.json" ] && jq '{label, at, harness, summarizerLive, sessions: (.sessions | map_values({history_segment_count, model_usage, statusLines, captureStatus}))}' "$d/ledger-$l.json" > "$dest/$c/ledger-$l.json"
    done
done
du -sh "$dest" | cut -f1
