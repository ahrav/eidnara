#!/bin/bash
# probe-big.sh: the fixture of the probe's second question: what an open Kernel store costs a process when the store
# is large. One root, 10,000 records of one workspace, settled and stopped; its kernel directory copied four times;
# multi_open over one and over four of the copies, twice.
# usage: probe-big.sh
. /data/tsw/tmp/h435-fFtx8a/rig/lib.sh
OUT="$S/out/probe-big"; mkdir -p "$OUT"; rm -f "$OUT"/*
cd "$S" || exit 1
start_root pk || exit 1
bun rig/seed.ts pk ws-a "$MA" 0 10000 8 "$OUT/seed-a.txt" > "$OUT/seed.json"
quiet pk seeded
"$H" pk stop > /dev/null 2>&1
stat -c '%s %n' pk/eidnara/context/kernel/kernel.sqlite > "$OUT/store-bytes.txt"
mkdir -p probe-big
for i in 0 1 2 3; do cp -a pk/eidnara/context/kernel "probe-big/k$i"; done
rm -rf "$S/pk"
for run in 1 2; do
  taskset -c 0-23 ./multi_open probe-big/k0 > "$OUT/multi-open-1-run$run.jsonl" 2> "$OUT/multi-open-1-run$run.err"
  taskset -c 0-23 ./multi_open probe-big/k0 probe-big/k1 probe-big/k2 probe-big/k3 > "$OUT/multi-open-4-run$run.jsonl" 2> "$OUT/multi-open-4-run$run.err"
done
rm -rf probe-big
cat "$OUT/store-bytes.txt"; cat "$OUT"/multi-open-*-run1.jsonl
echo "probe-big done"
