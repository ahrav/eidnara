#!/bin/sh
# Seat h297: one run with a meter, a temporary directory and a data root of its own (after seat h244's run-one.sh).
# Usage, from the repository root:
#   RUNS=<dir> SCRATCH=<dir> outside-h297/run-one.sh <pi|opencode> <run-name> <base-port> [arguments of day.ts]
# The run's temporary directory (the daemon's data root, the harness's home) is removed at the end; the records stay.
set -u
PATH=/opt/node/line-24/bin:$PATH
export PATH
harness=$1
name=$2
port=$3
shift 3
out=$RUNS/$name
TMPDIR=$SCRATCH/t/$port
export TMPDIR
rm -rf "$TMPDIR"
mkdir -p "$out/dump" "$TMPDIR"
echo '{}' > "$out/control.json"
METER_DUMP_DIR=$out/dump node outside-h297/meter.mjs "$port" "$out/meter.jsonl" "$out/control.json" > "$out/meter.out" 2>&1 &
meter=$!
sleep 1
bun outside-h297/day.ts --harness "$harness" --out "$out" --meter-port "$port" --control "$out/control.json" --meter-log "$out/meter.jsonl" "$@" > "$out/driver.out" 2>&1
echo "EXIT $?" >> "$out/driver.out"
kill "$meter"
rm -rf "$out/dump" "$TMPDIR"
date -u +%FT%TZ > "$out/done"
