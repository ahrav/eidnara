#!/bin/bash
# Applies one planted break to the checkout, builds by the header's two cargo lines, runs the walk whole with the
# recording lines, and takes the break out again. $1 scratch, $2 patch file, $3 run name
S=$1; P=$2; N=$3
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 9
git apply "$P" || exit 8
mkdir -p "$S/runs/$N"
git diff --stat > "$S/runs/$N/planted.txt"
{
  cargo +1.98 build -p daemon --bin eidnara-host --locked 2>&1 | tail -3
  cargo +1.98 build --locked -p portable-conformance --example resumed_task 2>&1 | tail -2
} > "$S/runs/$N/build.log" 2>&1
H369_DUMP="$S/runs/$N/dump.jsonl" "$S/walk.sh" "$S" "$N"
git apply -R "$P"
echo done > "$S/runs/$N/done"
