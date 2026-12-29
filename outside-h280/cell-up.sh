#!/bin/sh
# Seat h280: one cell's stage. A meter of its own, the fixture daemon and the harness's terminal interface in a
# tmux window of the seat's own tmux server (socket $S/tmux.sock). Usage, from the repository root:
#   S=<scratch> RUNS=<dir> outside-h280/cell-up.sh <pi|opencode> <cell-name> <base-port> [control-extra-json] [config-extra-json]
set -u
harness=$1
name=$2
port=$3
control_extra=${4:-\{\}}
config_extra=${5:-\{\}}
out=$RUNS/$name
mkdir -p "$out/dump" "$S/cache"
echo '{}' > "$out/control.json"
CLEAN="env -i PATH=/opt/node/line-24/bin:/home/tsw/.local/bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.cargo/bin HOME=$S/home TMPDIR=$TMPDIR XDG_CACHE_HOME=$S/cache TERM=xterm-256color LANG=C.UTF-8"
mkdir -p "$S/home"
$CLEAN METER_DUMP_DIR="$out/dump" node outside-h280/meter.mjs "$port" "$out/meter.jsonl" "$out/control.json" > "$out/meter.out" 2>&1 &
echo $! > "$out/meter.pid"
sleep 1
$CLEAN bun outside-h280/stage.ts --harness "$harness" --out "$out" --meter-port "$port" --control "$out/control.json" \
    --fixture "$S/target/release/examples/direct_host_fixture" --control-extra "$control_extra" --config-extra "$config_extra" ${STAGE_FLAGS:-} > "$out/stage.out" 2>&1 &
echo $! > "$out/stage.pid"
n=0
while [ $n -lt 600 ]; do
    if grep -q "STAGE READY" "$out/stage.out" 2>/dev/null; then break; fi
    if ! kill -0 "$(cat "$out/stage.pid")" 2>/dev/null; then echo "stage ended early"; tail -5 "$out/stage.out"; exit 1; fi
    sleep 0.5
    n=$((n + 1))
done
grep -q "STAGE READY" "$out/stage.out" || { echo "stage not ready"; exit 1; }
$CLEAN tmux -S "$S/tmux.sock" new-session -d -s "$name" -x 150 -y 45 "sh $out/launch.sh; echo EXITED \$? > $out/harness-exit.txt"
echo "up $name"
