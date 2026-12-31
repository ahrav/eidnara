#!/bin/bash
# h415 rig: the to-do cases of one person, one after the other. usage: batch-todo.sh PERSON CASE:STEPS:ARM ...
S=/data/tsw/tmp/h415.82gIwn
U=$1; shift
for SPEC in "$@"; do
  C=${SPEC%%:*}; REST=${SPEC#*:}; STEPS=${REST%%:*}; ARM=${REST#*:}
  if [ "$ARM" = L ]; then TOP='"retention": { "transient_tools": ["bash"] },'; else TOP=''; fi
  wc -l < $S/rig2/peer.jsonl > $S/run/$U$C.from
  H415_STEPS=$S/rig/steps415/$STEPS timeout 700 $S/rig/case2.sh $U $C "$TOP" '' 8000 keep > $S/run/$U$C.case.log 2>&1
  (cd $S/src/packages/e2e-tests && bun $S/rig/reqtrace.ts $S/rig2/peer.jsonl $(cat $S/run/$U$C.from) $S/$U/w zq${U}${C}r zq${U}${C}b zq${U}${C}f > $S/run/$U$C.trace 2>&1)
  echo "$(date -u +%H:%M:%S) $U$C done" >> $S/run/batch-todo-$U.log
done
