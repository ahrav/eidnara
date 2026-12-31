#!/bin/bash
# h464 rig: the day under the list that names read alone, behind the person's second runs. usage: round3.sh p|o
S=/data/tsw/tmp/h464.uaNOgB
U=$1
for i in $(seq 1 200); do grep -q "round2 $U ended" $S/run/batch.log && break; sleep 5; done
$S/rig/case.sh $U r1 '"retention": { "transient_tools": ["read"] },' > $S/run/${U}r1.case.log 2>&1
echo "$(date -u +%H:%M:%S) round3 $U ended" >> $S/run/batch.log
