#!/bin/bash
# usage: series.sh p|o MODE WAY...
S=/data/tsw/tmp/h348.aQ8yDF
U=$1; MODE=$2; shift 2
for W in "$@"; do
  $S/rig/walk.sh $U $W $MODE >> $S/run/$U-series-$MODE.log 2>&1
  echo "$(date -u +%H:%M:%S) $U $W $MODE done" >> $S/run/series.progress
done
echo "$(date -u +%H:%M:%S) $U series $MODE END" >> $S/run/series.progress
