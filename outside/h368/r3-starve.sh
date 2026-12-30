#!/bin/sh
# Outside seat h368, run 3: slack. The release's directory on the pinned build and on the real build of the tip, the
# whole run (suite, gateways, daemon) held to one CPU that K busy loops of this script's own share with it, so that
# the run gets about one part in K+1 of that CPU. The loops are this script's children and end with it.
# Usage: r3-starve.sh <out dir> <cpu> <K>...
set -u
out=$1 cpu=$2
shift 2
here=$(cd "$(dirname "$0")" && pwd)
one=$here/one.sh
mkdir -p "$out"
for k in "$@"; do
  pids=
  i=0
  while [ "$i" -lt "$k" ]; do
    taskset -c "$cpu" sh -c 'while :; do :; done' &
    pids="$pids $!"
    i=$((i + 1))
  done
  taskset -c "$cpu" "$one" "$out" "starve-$k-pinned" pinned v1
  taskset -c "$cpu" "$one" "$out" "starve-$k-real" real v1
  [ -z "$pids" ] || kill $pids 2>/dev/null
  wait 2>/dev/null
done
