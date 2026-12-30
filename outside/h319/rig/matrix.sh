#!/bin/bash
# Seat h319: the sixteen combinations in Pi and in OpenCode, one lane a cell: bash matrix.sh <replicate number>
# A cell is <pi|oc>-<combo>-r<replicate>; its lane's scripted model listens on a port of its own.
S=/data/tsw/tmp/h319.lLnvYC
rep=$1
cd $S/rig || exit 9
mkdir -p $S/lanes
n=0
for combo in 1111 0111 1011 1101 1110 0011 0101 0110 1001 1010 1100 0001 0010 0100 1000 0000; do
  for harness in pi opencode; do
    n=$((n + 1))
    short=pi; [ "$harness" = opencode ] && short=oc
    cell=$short-$combo-r$rep
    port=$((18400 + rep * 100 + n))
    nohup ./lane16.sh "m$rep-$n" "$port" "$harness" "$combo" "$cell" > "$S/lanes/$cell.log" 2>&1 &
    echo $! > "$S/lanes/$cell.pid"
    sleep 1.5
  done
done
echo "MATRIX-LAUNCHED $rep $(date -u +%T)"
