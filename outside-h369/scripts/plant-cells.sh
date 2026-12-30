#!/bin/bash
# As plant.sh, with the cells that $4 names, and the tip's build put back at the end.
S=$1; P=$2; N=$3; CELLS=$4
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 9
git apply "$P" || exit 8
mkdir -p "$S/runs/$N"
git diff --stat > "$S/runs/$N/planted.txt"
cargo +1.98 build -p daemon --bin eidnara-host --locked > "$S/runs/$N/build.log" 2>&1
H369_CELLS=$CELLS H369_DUMP="$S/runs/$N/dump.jsonl" "$S/walk.sh" "$S" "$N"
git apply -R "$P"
cargo +1.98 build -p daemon --bin eidnara-host --locked > "$S/runs/$N/build-back.log" 2>&1
echo done > "$S/runs/$N/done"
