#!/bin/bash
# One lane of a question of the lead's (seat h509): bash q-lane.sh <lane> <model> <out dir name> <cell prefix> <prompt> <n>...
# One call of the harness for each run. At the first end that is a stop or has no name the lane writes its kind and
# its minute, marks the arm as stopped and ends; a throttle or a server fault is written and the lane goes on.
S=/data/tsw/tmp/h509.sBC2w0
lane=$1; model=$2; out=$3; prefix=$4; prompt=$5; shift 5
for n in "$@"; do
  [ -e $S/out/real-STOP ] && { echo "ENDED $(date -u +%H:%M) lane $lane before $n: the arm is stopped ($(cat $S/out/real-STOP))" >> $S/out/$out-$lane.log; exit 3; }
  cell=$prefix-$lane-$n
  bash $S/rig/q-run.sh $lane $model $n $out $cell "$prompt" >> $S/out/$out-$lane.log 2>&1
  last=$(tail -1 $S/out/$out/$cell.jsonl 2>/dev/null)
  iserr=$(echo "$last" | jq -r 'if .type=="result" then (.is_error|tostring) else "none" end' 2>/dev/null)
  refusal=$(grep -c '"stop_reason":"refusal"' $S/out/$out/$cell.jsonl 2>/dev/null)
  if [ "$iserr" != "false" ] || [ "$refusal" != "0" ]; then
    text=$(echo "$last" | jq -r '(.result // .error // "") | tostring' 2>/dev/null | head -c 300)
    if [ "$refusal" = "0" ] && echo "$text $(head -c 600 $S/out/$out/$cell.err)" | grep -qiE 'thrott|429|too many requests|overloaded|5[0-9][0-9] |internal server|service unavailable|ECONNRESET|socket hang up'; then
      echo "FAULT $(date -u +%H:%M) $cell: a throttle or a server fault; the lane goes on with its next run" >> $S/out/$out-$lane.log
    else
      echo "STOP $(date -u +%H:%M) $cell: is_error=$iserr refusal=$refusal" > $S/out/real-STOP
      echo "STOP $(date -u +%H:%M) $cell: is_error=$iserr refusal=$refusal; the lane ends here" >> $S/out/$out-$lane.log
      exit 3
    fi
  fi
done
echo "LANE DONE $lane $(date -u +%T)" >> $S/out/$out-$lane.log
