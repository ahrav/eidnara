#!/bin/bash
# kill-lab.sh LAB...: ends the driver and the lab process of each named lab of this seat with every process below them
S=/data/tsw/tmp/h268.CwYOBU
tree() { for c in $(ps -o pid= --ppid "$1" 2>/dev/null); do tree "$c"; done; echo "$1"; }
for lab in "$@"; do
  for f in $S/run-$lab.pid $S/lab-$lab/lab.pid; do
    [ -f "$f" ] || continue
    p=$(cat "$f"); [ -d /proc/$p ] || continue
    pids=$(tree $p)
    kill -TERM $pids 2>/dev/null
  done
done
sleep 2
for lab in "$@"; do
  for f in $S/run-$lab.pid $S/lab-$lab/lab.pid; do
    [ -f "$f" ] || continue
    p=$(cat "$f"); [ -d /proc/$p ] || continue
    kill -KILL $(tree $p) 2>/dev/null
  done
done
echo "ended: $*"
