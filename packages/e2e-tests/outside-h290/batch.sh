#!/bin/sh
# Outside seat h290: runs the named variants of the day, some at a time, each in a directory whose name has one length.
# usage: batch.sh <runs root> <harness: opencode|pi> <prefix letter> <parallel> <first index> <variant>...
root=$1; harness=$2; prefix=$3; parallel=$4; index=$5; shift 5
mkdir -p "$root/r" "$root/log" "$root/t"
running=0
for variant in "$@"; do
    name=$(printf '%s%02d' "$prefix" "$index")
    index=$((index + 1))
    printf '%s\t%s\t%s\n' "$name" "$harness" "$variant" >> "$root/map.tsv"
    TMPDIR="$root/t" bun outside-h290/day.ts "$root/r/$name" --variant "$variant" --harness "$harness" $H290_ARGS > "$root/log/$name.log" 2>&1 &
    running=$((running + 1))
    if [ "$running" -ge "$parallel" ]; then wait; running=0; fi
done
wait
echo "batch done: $(date -u +%H:%M:%S)" >> "$root/log/batches.log"
