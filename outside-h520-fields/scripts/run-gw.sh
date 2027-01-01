#!/bin/bash
# run-gw.sh <label> <binary> <data root> <home> <cfg> <bind json line> [VAR=value ...]
# Starts one gateway with a FIFO on its input, binds, sends one Find, scans its image for the root key, ends it.
set -u
SCR=$(cat ~/research/outside/scratch-path.txt)
label=$1; bin=$2; root=$3; home=$4; cfg=$5; bind=$6; shift 6
probe=/data/tsw/checkout/target/debug/examples/scope_probe
cd "$SCR"
rm -f "gw-$label.in"; mkfifo "gw-$label.in"
env -i HOME="$home" XDG_CONFIG_HOME="$cfg" XDG_DATA_HOME="$root" PATH=/usr/bin:/bin "$@" "$bin" gateway < "gw-$label.in" > "logs/gw-$label.out" 2> "logs/gw-$label.err" &
pid=$!
exec 7> "gw-$label.in"
printf '%s\n' "$bind" >&7
sleep 2
handle=$(head -1 "logs/gw-$label.out" | jq -r '.handle // empty')
echo "[$label] bind: $(head -1 "logs/gw-$label.out" | jq -c 'del(.handle) | {version, scope, error: (.error // null)}')"
if [ -n "$handle" ]; then
  printf '{"find":{"request_id":"f1","handle":"%s","query":"h520 marker","sources":["memory"],"limit":4,"deadline_ms":2000}}\n' "$handle" >&7
  sleep 2
  echo "[$label] find: $(sed -n 2p "logs/gw-$label.out" | jq -c '{request_id, results: (.results|length), sources: .sources}' 2>/dev/null || sed -n 2p "logs/gw-$label.out" | cut -c1-300)"
fi
echo "[$label] image: $("$probe" memscan "$pid" "$root/eidnara/run/connection.json" 2>&1 | tr '\n' ' ')"
echo "[$label] /proc/$pid/fd: $(ls /proc/$pid/fd 2>&1 | wc -l) entries listed; $(ls -l /proc/$pid/fd 2>&1 | grep -c memfd) memfd; first error: $(ls /proc/$pid/fd 2>&1 >/dev/null | head -1)"
exec 7>&-
wait "$pid"; echo "[$label] exit status $?"
grep -c . "logs/gw-$label.err" | sed "s/^/[$label] log lines: /"
