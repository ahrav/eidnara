#!/bin/bash
# Seat h319: the six variants in Pi and in OpenCode, one lane a cell: bash run-all.sh <replicate> [variants...]
S=/data/tsw/tmp/h319.lLnvYC
rep=$1; shift
variants=${@:-ship nosum capoff compoff memoff alloff}
cd $S/rig || exit 9
mkdir -p $S/lanes
n=0
for variant in $variants; do
  for harness in pi opencode; do
    n=$((n + 1))
    short=pi; [ "$harness" = opencode ] && short=oc
    cell=$short-$variant-r$rep
    port=$((18400 + rep * 100 + n))
    nohup ./lane.sh "m$rep-$n" "$port" "$harness" "$variant" "$cell" > "$S/lanes/$cell.log" 2>&1 &
    echo $! > "$S/lanes/$cell.pid"
    sleep 1.5
  done
done
echo "LAUNCHED $rep $(date -u +%T)"
