#!/bin/bash
# As shards.sh, against the payload of the build with the planted fault.
# usage: shards-mutant.sh <name> <shards> <seed> <cases> <sizes> [further arguments of run.ts]
set -u
export PATH=/opt/node/line-24/bin:$PATH
S=$(cat /home/tsw/research/outside/scratch.path)
name=$1; shards=$2; seed=$3; cases=$4; sizes=$5; shift 5
out=/home/tsw/research/outside/runs/$name
mkdir -p "$out"
cd /data/tsw/checkout/outside-h315 || exit 1
pids=()
for ((i = 0; i < shards; i++)); do
    rm -f "$out/shard-$i.jsonl"
    bun run.ts --root "$S/$name-$i" --payload "$S/${PLM:-plm}" --digest "$(cat "$S/${DIGM:-digest-m.txt}")" --seed "$seed" --cases "$cases" --sizes "$sizes" --shard "$i/$shards" --out "$out/shard-$i.jsonl" "$@" > "$out/shard-$i.log" 2>&1 &
    pids+=($!)
done
status=0
for pid in "${pids[@]}"; do wait "$pid" || status=1; done
cat "$out"/shard-*.jsonl > "$out/all.jsonl"
echo "done $name status $status lines $(wc -l < "$out/all.jsonl")" > "$out/done.txt"
