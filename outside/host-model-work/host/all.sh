#!/usr/bin/env bash
# Runs every case twice and each control once, each on a data root of its own, side by side.
# usage: all.sh <payload dir> <payload manifest digest> <roots dir> <records dir>
here=$(cd "$(dirname "$0")" && pwd)
for c in done stop deadline budget late crash; do
  for n in 1 2; do "$here/run.sh" "$c" "$n" "$@" & done
done
for c in stop-control deadline-control; do "$here/run.sh" "$c" 1 "$@" & done
wait
