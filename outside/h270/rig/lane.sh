#!/bin/bash
# Seat h270, one lane: bash lane.sh <lane> <port> <script.ts> "<place> <direction>"... ; a cell starts from a fresh tree and data root.
S=/data/tsw/tmp/h270.MAVagl
lane=$1; port=$2; script=$3; shift 3
cd "$S/rig" || exit 9
build=$(case "${H270_BUILD:-}" in 3) echo q;; "") echo "";; *) echo p;; esac)
prefix=$build$(case "$script" in round.ts) [ "${H270_LATE:-}" = 1 ] && echo l || echo r;; acts.ts) echo a;; *) echo x;; esac)
for spec in "$@"; do
  set -- $spec
  cell="$prefix$1$2"
  rm -rf "$S/w/$cell" "$S/d/$cell" "$S/out/$cell.json"
  rm -f "$S/peer-$lane/logs/$cell-"*.jsonl "$S/peer-$lane/hold"
  echo "$(date -u +%T) lane $lane starts: $script $spec"
  timeout 900 /usr/bin/bun "$script" "$lane" "$port" $spec
  echo "$(date -u +%T) lane $lane ended: $script $spec (exit $?)"
done
echo "LANE-DONE $(date -u +%T)"
