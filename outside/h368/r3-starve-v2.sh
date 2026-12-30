#!/bin/sh
# Outside seat h368, run 3 on version 2's directory: the real build of the tip on one CPU shared with K busy loops.
# Usage: r3-starve-v2.sh <out dir> <cpu> <K>...
set -u
out=$1 cpu=$2
shift 2
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out"
for k in "$@"; do
  pids=
  i=0
  while [ "$i" -lt "$k" ]; do
    taskset -c "$cpu" sh -c 'while :; do :; done' &
    pids="$pids $!"
    i=$((i + 1))
  done
  taskset -c "$cpu" "$here/one.sh" "$out" "starve-$k-real-v2" real v2
  [ -z "$pids" ] || kill $pids 2>/dev/null
  wait 2>/dev/null
done
