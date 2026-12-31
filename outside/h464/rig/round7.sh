#!/bin/bash
# h464 rig: the prototype's second commit (capture leaves a given file's lines out): the notes file at the terminal
# (h3, h4), the plain file at the terminal (k3) and the day (q3), under the full list. usage: round7.sh p|o
S=/data/tsw/tmp/h464.uaNOgB
U=$1
LP='"retention": { "transient_tools": ["read", "bash", "grep", "find", "ls", "edit", "write"] },'
LO='"retention": { "transient_tools": ["read", "bash", "grep", "glob", "list", "edit", "write", "task"] },'
[ "$U" = p ] && TOP="$LP" || TOP="$LO"
[ "$U" = p ] && D1=35 || D1=36
[ "$U" = p ] && D2=37 || D2=38
DAYS=$D1 $S/rig/tui2.sh $U h3 "$TOP" > $S/run/${U}h3.tui.log 2>&1
DAYS=$D2 $S/rig/tui2.sh $U h4 "$TOP" > $S/run/${U}h4.tui.log 2>&1
$S/rig/tui.sh $U k3 "$TOP" > $S/run/${U}k3.tui.log 2>&1
$S/rig/case.sh $U q3 "$TOP" > $S/run/${U}q3.case.log 2>&1
echo "$(date -u +%H:%M:%S) round7 $U ended" >> $S/run/batch.log
