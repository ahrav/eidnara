#!/bin/bash
# Seat h319: the same six variants on the tip's install (i2, h2): bash run-tip.sh <replicate>
S=/data/tsw/tmp/h319.lLnvYC
rep=$1; shift
variants=${@:-ship nosum capoff compoff memoff alloff}
cd $S/rig || exit 9
export H319_VARIANT=2
n=0
for variant in $variants; do
  for harness in pi opencode; do
    n=$((n + 1))
    short=pi; [ "$harness" = opencode ] && short=oc
    cell=$short-$variant-t$rep
    port=$((18700 + rep * 100 + n))
    nohup ./lane.sh "t$rep-$n" "$port" "$harness" "$variant" "$cell" > "$S/lanes/$cell.log" 2>&1 &
    echo $! > "$S/lanes/$cell.pid"
    sleep 1.5
  done
done
echo "LAUNCHED tip $rep $(date -u +%T)"
