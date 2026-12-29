#!/usr/bin/env bash
# Seat h230: one command to a running drive.ts, and its answer.
#   send.sh <control-dir> <label> '<json command>' [seconds to wait, default 300]
set -u
dir="$1"; label="$2"; json="$3"; limit="${4:-300}"
n=$(find "$dir/in" -maxdepth 1 -name '*.json' | wc -l)
name=$(printf '%03d-%s' "$((n + 1))" "$label")
printf '%s\n' "$json" > "$dir/in/$name.json.tmp" && mv "$dir/in/$name.json.tmp" "$dir/in/$name.json"
for _ in $(seq 1 $((limit * 5))); do
    [ -f "$dir/out/$name.json" ] && { cat "$dir/out/$name.json"; echo; exit 0; }
    sleep 0.2
done
echo "no answer to $name within $limit s" >&2
exit 1
