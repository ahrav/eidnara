#!/bin/bash
# h464 rig: the second runs of one person: the day under the full list and under no list, then the real terminal under no list.
S=/data/tsw/tmp/h464.uaNOgB
U=$1
$S/rig/batch.sh $U f2 n2
$S/rig/tui.sh $U g0 '' > $S/run/${U}g0.tui.log 2>&1
echo "$(date -u +%H:%M:%S) round2 $U ended" >> $S/run/batch.log
