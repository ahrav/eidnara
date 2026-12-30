#!/bin/bash
# Seat h321: every place in turn for one person. bash all.sh <person> <place>...
S=/data/tsw/tmp/h321.B1pic7
p=$1; shift
for place in "$@"; do bash /home/tsw/research/outside/rig/place.sh "$p" "$place" > "$S/out/place-run-$p-$place.log" 2>&1; tail -n 1 "$S/out/place-run-$p-$place.log"; done
echo "ALL-DONE $p $(date -u +%T)"
