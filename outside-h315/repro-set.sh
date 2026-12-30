#!/bin/bash
# Runs one case a process, each on a daemon of its own. usage: repro-set.sh <name> <payload dir> <digest file> <law:road:size> <seed>...
set -u
export PATH=/opt/node/line-24/bin:$PATH
S=$(cat /home/tsw/research/outside/scratch.path)
name=$1; payload=$2; digest=$3; what=$4; shift 4
out=/home/tsw/research/outside/runs/$name
mkdir -p "$out"
cd /data/tsw/checkout/outside-h315 || exit 1
pids=()
for seed in "$@"; do
    rm -f "$out/seed-$seed.jsonl"
    bun run.ts --root "$S/$name-$seed" --payload "$payload" --digest "$(cat "$digest")" --repro "$what:$seed" --shrink-ms 600000 --out "$out/seed-$seed.jsonl" > "$out/seed-$seed.log" 2>&1 &
    pids+=($!)
done
for pid in "${pids[@]}"; do wait "$pid"; done
cat "$out"/seed-*.jsonl > "$out/all.jsonl"
echo "done $name lines $(wc -l < "$out/all.jsonl")" > "$out/done.txt"
