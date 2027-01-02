#!/bin/bash
# Seat h686: one data root, two releases: a short day on the first (which brings the daemon its copy), the daemon stopped, then the long session on the second.
# Usage: mix.sh <cell> <port> <seed config cell> <seed harness dir> <seed node bin> <second config cell> <second harness dir> <second node bin>
S=/data/tsw/tmp/h686.6ZSzto
cell=$1; port=$2
H686_MODE=seed H686_KEEP=1 H686_CONFIG_CELL=$3 $S/rig/day.sh "$cell" "$port" pi $S/harness/$4/node_modules/.bin $5
mv $S/out/$cell.json $S/out/$cell-seed.json
ls $S/d/$cell/eidnara/harness-closures > $S/logs/mix-$cell-closures.txt 2>&1
H686_MODE=limit H686_CONFIG_CELL=$6 $S/rig/day.sh "$cell" "$port" pi $S/harness/$7/node_modules/.bin $8
echo "MIX-DONE $cell"
