#!/bin/sh
# Seat h446 (after seat h403): one cell's stage, after outside-h280/cell-up.sh, with no terminal: a meter of its own and the fixture
# daemon with an isolated home for the harness. The drivers (rpc.ts, oc.sh) start the harness themselves, through
# the stage's launch.sh. Usage, from the repository root:
#   S=<scratch> RUNS=<dir> outside/h446-usability/up.sh <pi|opencode> <cell-name> <base-port> [control-extra-json] [config-extra-json]
set -u
harness=$1
name=$2
port=$3
control_extra=${4:-\{\}}
config_extra=${5:-\{\}}
here=outside/h446-usability
out=$RUNS/$name
mkdir -p "$out/dump" "$S/cache" "$S/home"
echo '{}' > "$out/control.json"
CLEAN="env -i PATH=/opt/node/line-24/bin:/home/tsw/.local/bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.cargo/bin HOME=$S/home TMPDIR=$TMPDIR XDG_CACHE_HOME=$S/cache TERM=xterm-256color LANG=C.UTF-8"
$CLEAN METER_DUMP_DIR="$out/dump" node $here/meter.mjs "$port" "$out/meter.jsonl" "$out/control.json" > "$out/meter.out" 2>&1 &
echo $! > "$out/meter.pid"
sleep 1
$CLEAN bun $here/stage.ts --harness "$harness" --out "$out" --meter-port "$port" --control "$out/control.json" \
    --fixture "$PWD/target/release/examples/direct_host_fixture" --control-extra "$control_extra" --config-extra "$config_extra" ${STAGE_FLAGS:-} > "$out/stage.out" 2>&1 &
echo $! > "$out/stage.pid"
n=0
while [ $n -lt 900 ]; do
    if grep -q "STAGE READY" "$out/stage.out" 2>/dev/null; then break; fi
    if ! kill -0 "$(cat "$out/stage.pid")" 2>/dev/null; then echo "stage ended early"; tail -5 "$out/stage.out"; exit 1; fi
    sleep 0.5
    n=$((n + 1))
done
grep -q "STAGE READY" "$out/stage.out" || { echo "stage not ready"; exit 1; }
echo "up $name"
