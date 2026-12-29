#!/bin/bash
# run-all.sh [kills-per-lineage] [minutes]: starts lineages 1 to 8 in the background.
# Each lineage stops at its kill count or at the deadline, whichever comes first.
KILLS=${1:-30}
MINUTES=${2:-40}
DEADLINE=$(( ($(date +%s) + MINUTES * 60) * 1000 ))
for N in 1 2 3 4 5 6 7 8; do
    /home/tsw/research/outside/h260/kill/run-lineage.sh "$N" "$KILLS" "$DEADLINE"
done
