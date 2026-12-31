#!/bin/bash
# h464 rig: the prototype's build under the full list with source capture on (u1). usage: round6.sh p|o
S=/data/tsw/tmp/h464.uaNOgB
U=$1
for i in $(seq 1 200); do grep -q "round5 $U ended" $S/run/batch.log && break; sleep 5; done
LP='"retention": { "transient_tools": ["read", "bash", "grep", "find", "ls", "edit", "write"] }, "source_capture": { "enabled": true },'
LO='"retention": { "transient_tools": ["read", "bash", "grep", "glob", "list", "edit", "write", "task"] }, "source_capture": { "enabled": true },'
[ "$U" = p ] && TOP="$LP" || TOP="$LO"
$S/rig/case.sh $U u1 "$TOP" > $S/run/${U}u1.case.log 2>&1
echo "$(date -u +%H:%M:%S) round6 $U ended" >> $S/run/batch.log
