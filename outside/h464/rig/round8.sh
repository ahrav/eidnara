#!/bin/bash
# h464 rig: the prototype's second commit (capture leaves a given file's lines out): the notes file at the terminal
# (h5, h6), the plain file at the terminal (k5) and the day (q5), under the full list. usage: round8.sh p|o
S=/data/tsw/tmp/h464.uaNOgB
U=$1
LP='"retention": { "transient_tools": ["read", "bash", "grep", "find", "ls", "edit", "write"] },'
LO='"retention": { "transient_tools": ["read", "bash", "grep", "glob", "list", "edit", "write", "task"] },'
[ "$U" = p ] && TOP="$LP" || TOP="$LO"
[ "$U" = p ] && D1=35 || D1=36
[ "$U" = p ] && D2=37 || D2=38
DAYS=$D1 $S/rig/tui2.sh $U h5 "$TOP" > $S/run/${U}h5.tui.log 2>&1
DAYS=$D2 $S/rig/tui2.sh $U h6 "$TOP" > $S/run/${U}h6.tui.log 2>&1
$S/rig/tui.sh $U k5 "$TOP" > $S/run/${U}k5.tui.log 2>&1
$S/rig/case.sh $U q5 "$TOP" > $S/run/${U}q5.case.log 2>&1
echo "$(date -u +%H:%M:%S) round8 $U ended" >> $S/run/batch.log
