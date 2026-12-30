#!/bin/sh
# Outside seat h368, run 3 on a case directory of the caller's: the real build of the tip on one CPU shared with K
# busy loops. Usage: r3-starve-dir.sh <out dir> <cpu> <case directory> <label> <K>...
set -u
out=$1 cpu=$2 dir=$3 label=$4
shift 4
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
  taskset -c "$cpu" "$here/one.sh" "$out" "starve-$k-real-$label" real "$dir"
  [ -z "$pids" ] || kill $pids 2>/dev/null
  wait 2>/dev/null
done
