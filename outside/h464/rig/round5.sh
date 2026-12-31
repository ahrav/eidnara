#!/bin/bash
# h464 rig: the prototype's second runs (q2, k2) and the day under no list on the prototype's build (z1). usage: round5.sh p|o
S=/data/tsw/tmp/h464.uaNOgB
U=$1
for i in $(seq 1 200); do grep -q "proto $U 1 ended" $S/run/batch.log && break; sleep 5; done
$S/rig/proto.sh $U 2
$S/rig/case.sh $U z1 '' > $S/run/${U}z1.case.log 2>&1
echo "$(date -u +%H:%M:%S) round5 $U ended" >> $S/run/batch.log
