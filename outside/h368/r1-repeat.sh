#!/bin/sh
# Outside seat h368, run 1: repeatability. Each case directory N times unchanged on each provider, one run after the
# other on an idle host. Usage: r1-repeat.sh <out dir> <N>
set -u
out=$1 n=$2
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out"
i=1
while [ "$i" -le "$n" ]; do
  "$here/one.sh" "$out" "scripted-v1-$i" scripted v1
  "$here/one.sh" "$out" "scriptedboth-v1-$i" scripted-both v1
  "$here/one.sh" "$out" "scriptedwrite-v2-$i" scripted-write v2
  "$here/one.sh" "$out" "pinned-v1-$i" pinned v1
  "$here/one.sh" "$out" "real-v1-$i" real v1
  "$here/one.sh" "$out" "real-v2-$i" real v2
  i=$((i + 1))
done
