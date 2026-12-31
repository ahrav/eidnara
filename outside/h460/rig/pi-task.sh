#!/bin/bash
# One task in the native house (seat h460): a new Pi 1.12.0 session with Eidnara, a real model, one typed line.
# bash pi-task.sh <lane> <model> <task> <rep>
lane=$1; model=$2; task=$3; rep=$4
source /data/tsw/tmp/h460.7n0T02/rig/person-env.sh
source $S/rig/tasks.sh
P=$S/l/$lane/tidepool
cell=pi-$lane-$task-$rep
cd "$P" || exit 9
git reset -q --hard base && git clean -qfdx
t0=$(date +%s)
( cd $S/rig && timeout ${PI_TIMEOUT:-420} bun pi-run.ts $cell "$P" $model "$(task_prompt $task)" > $S/out/pi/$cell.out 2> $S/out/pi/$cell.err )
rc=$?
t1=$(date +%s)
cd "$P"
sc=$(score $task)
jq -cn --arg cell "$cell" --arg lane "$lane" --arg model "$model" --arg task "$task" --argjson rep "$rep" --argjson rc $rc --argjson secs $((t1-t0)) --argjson score "$sc" --arg at "$(date -u +%T)" '{cell:$cell,house:"pi",lane:$lane,model:$model,arm:"native",task:$task,rep:$rep,exit:$rc,secs:$secs,score:$score,ended:$at}' | tee $S/out/pi/$cell.score.json
