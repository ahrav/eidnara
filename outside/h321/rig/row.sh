#!/bin/bash
# Seat h321: one run in one line. bash row.sh <person> <place>
S=/data/tsw/tmp/h321.B1pic7
f=$S/out/acts-$1-$2.json
[ -f "$f" ] || { echo "$1|$2|no record"; exit 0; }
jq -r --arg p "$1" --arg pl "$2" -f /home/tsw/research/outside/rig/row.jq "$f"
