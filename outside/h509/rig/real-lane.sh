#!/bin/bash
# One lane of the real-model arm (seat h509): bash real-lane.sh <lane> <model> [<first task> <last task>]
# One call of the harness for each run. At the first end that is a stop or has no name (an error that is no throttle
# and no server fault), the lane writes its kind and its minute, marks the arm as stopped for the other lane as well,
# and ends: no second try, no next run and no next model behind it.
S=/data/tsw/tmp/h509.sBC2w0
lane=$1; model=$2
for task in $(seq ${3:-1} ${4:-5}); do
  for rep in 1 2 3 4 5; do
    [ -e $S/out/real-STOP ] && { echo "ENDED $(date -u +%H:%M) lane $lane before t$task r$rep: the arm is stopped ($(cat $S/out/real-STOP))" >> $S/out/real-$lane.log; exit 3; }
    bash $S/rig/real-run.sh $lane $model $task $rep >> $S/out/real-$lane.log 2>&1
    cell=real-$lane-t$task-r$rep
    last=$(tail -1 $S/out/${REAL_OUT:-real}/$cell.jsonl 2>/dev/null)
    iserr=$(echo "$last" | jq -r 'if .type=="result" then (.is_error|tostring) else "none" end' 2>/dev/null)
    refusal=$(grep -c '"stop_reason":"refusal"' $S/out/${REAL_OUT:-real}/$cell.jsonl 2>/dev/null)
    if [ "$iserr" != "false" ] || [ "$refusal" != "0" ]; then
      text=$(echo "$last" | jq -r '(.result // .error // "") | tostring' 2>/dev/null | head -c 300)
      if [ "$refusal" = "0" ] && echo "$text $(head -c 600 $S/out/${REAL_OUT:-real}/$cell.err)" | grep -qiE 'thrott|429|too many requests|overloaded|5[0-9][0-9] |internal server|service unavailable|ECONNRESET|socket hang up'; then
        echo "FAULT $(date -u +%H:%M) $cell: a throttle or a server fault; the lane goes on with its next run" >> $S/out/real-$lane.log
      else
        echo "STOP $(date -u +%H:%M) $cell: is_error=$iserr refusal=$refusal" > $S/out/real-STOP
        echo "STOP $(date -u +%H:%M) $cell: is_error=$iserr refusal=$refusal; the lane ends here" >> $S/out/real-$lane.log
        exit 3
      fi
    fi
  done
done
echo "LANE DONE $lane $(date -u +%T)" >> $S/out/real-$lane.log
