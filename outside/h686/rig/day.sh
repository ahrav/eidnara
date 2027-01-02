#!/bin/bash
# Seat h686: one cell's day. Usage: day.sh <cell> <port> <pi|opencode> <harness bin dir> [node bin dir]
S=/data/tsw/tmp/h686.6ZSzto
cell=$1; port=$2; harness=$3; hbin=$4; nbin=${5:-/opt/node/line-24/bin}
$S/rig/peer-up.sh "$cell" "$port" > /dev/null
cd $S/rig || exit 9
echo "$(date -u +%T) day starts: $cell"
env -i HOME=$S/p/$cell/h PATH=/usr/bin:/bin H686_HARNESS_BIN=$hbin H686_NODE_BIN=$nbin H686_KEEP=$H686_KEEP H686_MODE=$H686_MODE H686_CONFIG_CELL=$H686_CONFIG_CELL H686_SLOW=$H686_SLOW timeout 2400 /usr/bin/bun vday.ts "$cell" "$port" "$harness"
echo "$(date -u +%T) day ended: $cell (exit $?)"
echo "DAY-SH-DONE"
