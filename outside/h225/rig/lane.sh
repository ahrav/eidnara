#!/bin/bash
# One lane of the walk: bash lane.sh <lane> <port> <cell args>... ; each cell argument is "place direction style [kill]".
S=/data/tsw/tmp/h225.36SFUh
lane=$1; port=$2; shift 2
cd /home/tsw/research/outside/rig || exit 9
for spec in "$@"; do
  echo "$(date -u +%T) lane $lane starts: $spec"
  timeout 900 /usr/bin/bun cell.ts "$lane" "$port" $spec
  echo "$(date -u +%T) lane $lane ended: $spec (exit $?)"
done
echo "LANE-DONE $(date -u +%T)"
