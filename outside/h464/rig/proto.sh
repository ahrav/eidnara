#!/bin/bash
# h464 rig: the prototype's build under the full list: the day (q*), then the real terminal (k*). usage: proto.sh p|o N
S=/data/tsw/tmp/h464.uaNOgB
U=$1; N=$2
LP='"retention": { "transient_tools": ["read", "bash", "grep", "find", "ls", "edit", "write"] },'
LO='"retention": { "transient_tools": ["read", "bash", "grep", "glob", "list", "edit", "write", "task"] },'
[ "$U" = p ] && TOP="$LP" || TOP="$LO"
$S/rig/case.sh $U q$N "$TOP" > $S/run/${U}q$N.case.log 2>&1
$S/rig/tui.sh $U k$N "$TOP" > $S/run/${U}k$N.tui.log 2>&1
echo "$(date -u +%H:%M:%S) proto $U $N ended" >> $S/run/batch.log
