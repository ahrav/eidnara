#!/bin/bash
# One lane of the native house behind a real model (seat h509): bash native-lane.sh <lane> <model>
# One Pi session for each run. At the first end that is a stop or has no name the lane writes its kind and minute,
# marks the arm as stopped and ends; a throttle or a server fault is written and the lane goes on with its next run.
S=/data/tsw/tmp/h509.sBC2w0
lane=$1; model=$2
for task in 1 2 3 4 5; do
  for rep in 1 2; do
    [ -e $S/out/real-STOP ] && { echo "ENDED $(date -u +%H:%M) lane $lane before t$task r$rep: the arm is stopped" >> $S/out/native-$lane.log; exit 3; }
    [ -s $S/out/native/native-$lane-t$task-r$rep.summary.json ] || bash $S/rig/native-run.sh $lane $model $task $rep >> $S/out/native-$lane.log 2>&1
    cell=native-$lane-t$task-r$rep
    if [ ! -s $S/out/native/$cell.summary.json ] || grep -qiE '"stopReason":"(error|refusal|aborted)"|content.?filter' $S/out/native/$cell.jsonl; then
      if grep -qiE 'thrott|429|too many requests|overloaded|internal server|service unavailable|ECONNRESET' $S/out/native/$cell.jsonl $S/out/native/$cell.err 2>/dev/null && ! grep -qiE '"stopReason":"refusal"|content.?filter' $S/out/native/$cell.jsonl; then
        echo "FAULT $(date -u +%H:%M) $cell: a throttle or a server fault; the lane goes on" >> $S/out/native-$lane.log
      else
        echo "STOP $(date -u +%H:%M) $cell: an end that is a stop or has no name" > $S/out/real-STOP
        echo "STOP $(date -u +%H:%M) $cell; the lane ends here" >> $S/out/native-$lane.log
        exit 3
      fi
    fi
  done
done
echo "LANE DONE $lane $(date -u +%T)" >> $S/out/native-$lane.log
