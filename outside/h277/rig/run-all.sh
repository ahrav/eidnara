#!/bin/bash
# Seat h277: every cell in order, one process a cell, 14 shifted runs and one restart run each.
cd /data/tsw/tmp/h277.Cm7obu/rig || exit 9
for cell in "$@"; do
  echo "$(date -u +%T) START $cell"
  timeout 900 /usr/bin/bun race.ts "$cell" 14
  echo "$(date -u +%T) END $cell (exit $?)"
done
echo "ALL-DONE $(date -u +%T)"
