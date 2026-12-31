#!/bin/sh
# Seat h446 (after seat h403): end a cell and clear its data, after outside-h280/cell-down.sh. The small records in $RUNS/<cell> stay.
#   S=<scratch> RUNS=<dir> outside/h446-usability/down.sh <cell-name>
set -u
name=$1
out=$RUNS/$name
for f in "$out"/harness*.pid; do
    [ -f "$f" ] && kill "$(cat "$f")" 2>/dev/null
done
port=$(jq -r '.controlPort // empty' "$out/where.json" 2>/dev/null)
[ -n "$port" ] && curl -s --max-time 20 "http://127.0.0.1:$port/stop" > /dev/null 2>&1
n=0
while kill -0 "$(cat "$out/stage.pid" 2>/dev/null)" 2>/dev/null && [ $n -lt 40 ]; do sleep 0.5; n=$((n + 1)); done
kill "$(cat "$out/stage.pid" 2>/dev/null)" 2>/dev/null
kill "$(cat "$out/meter.pid" 2>/dev/null)" 2>/dev/null
data=$(jq -r '.dataRoot // empty' "$out/where.json" 2>/dev/null)
work=$(jq -r '.workdir // empty' "$out/where.json" 2>/dev/null)
# Processes that still name the cell's data root or home are written down, then ended (they are this cell's own).
sweep() {
    left=$(pgrep -a -f "$1" 2>/dev/null | grep -v pgrep | cut -c1-200)
    if [ -n "$left" ]; then
        printf '%s\n' "$left" >> "$out/left-processes.txt"
        pkill -f "$1" 2>/dev/null
        sleep 1
        pkill -9 -f "$1" 2>/dev/null
    fi
}
case "$data" in
"$TMPDIR"/h446-d-??????|"$TMPDIR"/opencode-e2e-????????????/data)
    sweep "$data"
    rm -rf "$data"
    ;;
esac
case "$work" in
"$TMPDIR"/pi-e2e-*-??????/work|"$TMPDIR"/opencode-e2e-????????????/work)
    sweep "$(dirname "$work")"
    rm -rf "$(dirname "$work")"
    ;;
esac
rm -rf "$out/dump"
echo "down $name"
