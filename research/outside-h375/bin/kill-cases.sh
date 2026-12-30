#!/bin/bash
# Seat h375: the example killed at its half way, and killed while its gateway is still coming up.
# Every process that is signalled here is one that this script started.
. /data/tsw/tmp/h375.Hpt5ex/env.sh
. "$S/rt.sh"
ROOT=$S/tip/data
GW=/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host
D=$S/p/t0
mine() { ps -u "$(id -un)" -o pid,ppid,stat,args | grep -E 'eidnara-host gateway|slow-gateway|resumed_task' | grep -v grep; }

echo "--- before: $(mine | wc -l) process lines"
rm -f "$S/state/k1.json"
# 1. killed at half way: the standard input stays open, as a terminal's does.
rm -f "$S/k1.fifo"; mkfifo "$S/k1.fifo"
sleep 600 > "$S/k1.fifo" &
keeper=$!
( run "$R" "$S/state/k1.json" "$D" t0alpha "$GW" gateway < "$S/k1.fifo" > "$OUT/k1.out" 2> "$OUT/k1.err" ) &
sleep 3
task=$(pgrep -n -f "resumed_task $S/state/k1.json")
echo "task pid=$task; lines after 3 s:"; mine
echo "children of the task: $(pgrep -P "$task" | wc -l)"
kill -KILL "$task"; sleep 1
echo "after the kill: $(mine | wc -l) process lines; the state file: $(cat "$S/state/k1.json")"
grep -v '^{"event"' "$OUT/k1.err"
kill "$keeper" 2>/dev/null

# 2. killed while the gateway comes up: a gateway program of the seat's own that waits 4 s, then becomes the gateway.
cat > "$S/slow-gateway.sh" <<'EOS'
#!/bin/bash
# slow-gateway: waits, then is the gateway.
sleep 4
exec /data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host "$@"
EOS
chmod +x "$S/slow-gateway.sh"
rm -f "$S/state/k2.json"
( HOME="$S/home" XDG_CONFIG_HOME="$S/home/.config" XDG_DATA_HOME="$ROOT" "$R" "$S/state/k2.json" "$D" t0alpha "$S/slow-gateway.sh" gateway < /dev/null > "$OUT/k2.out" 2> "$OUT/k2.err" ) &
sleep 1
task=$(pgrep -n -f "resumed_task $S/state/k2.json")
echo "task pid=$task; lines after 1 s:"; mine
kill -KILL "$task"
sleep 1; echo "1 s after the kill: $(mine | wc -l) process lines"; mine
sleep 5; echo "6 s after the kill: $(mine | wc -l) process lines"; mine
ls "$S/state/" | grep -c '^k2' ; cat "$OUT/k2.err"
