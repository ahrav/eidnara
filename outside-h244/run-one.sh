#!/bin/sh
# Seat h244: one run with a meter of its own. Usage, from the repository root:
#   RUNS=<dir> outside-h244/run-one.sh <pi|opencode> <run-name> <base-port> [plan.json|-] [more arguments of day.ts]
set -u
PATH=/opt/node/line-24/bin:$PATH
export PATH
harness=$1
name=$2
port=$3
plan=${4:--}
shift 3
[ $# -gt 0 ] && shift
out=$RUNS/$name
mkdir -p "$out/dump"
echo '{}' > "$out/control.json"
METER_DUMP_DIR=$out/dump node outside-h244/meter.mjs "$port" "$out/meter.jsonl" "$out/control.json" > "$out/meter.out" 2>&1 &
meter=$!
sleep 1
if [ "$plan" = "-" ]; then
    bun outside-h244/day.ts --harness "$harness" --out "$out" --meter-port "$port" --control "$out/control.json" --meter-log "$out/meter.jsonl" "$@" > "$out/driver.out" 2>&1
else
    bun outside-h244/day.ts --harness "$harness" --out "$out" --meter-port "$port" --control "$out/control.json" --meter-log "$out/meter.jsonl" --plan "$plan" "$@" > "$out/driver.out" 2>&1
fi
echo "EXIT $?" >> "$out/driver.out"
kill "$meter"
