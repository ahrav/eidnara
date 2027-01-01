#!/bin/bash
# One task in the native house behind a real model (seat h509): bash native-run.sh <lane> <model> <task 1-5> <rep 1-2>
# The same plain sentence as the tool-only house's plain wording, typed once in a new Pi 1.12.0 session of a fresh project.
S=/data/tsw/tmp/h509.sBC2w0
lane=$1; model=$2; task=$3; rep=$4
n=$(( (task-1)*5 + rep )); D=$S/r/$lane/$n; P=$D/tidepool
case $task in
  1) prompt="Remember for this project: we deploy the tidepool service only on Tuesdays." ;;
  2) prompt="The rule about the release tag changed: it is an egret number now, not a heron number. Update the project memory." ;;
  3) prompt="We ship the tidepool service from the lagoon branch now, not from the harbor branch. Update the project memory." ;;
  4) prompt="We no longer tag tidepool releases with a bird number. Take that rule out of the project memory." ;;
  5) prompt="We dropped the quillfish linter. Take the rule about it out of the project memory." ;;
esac
cell=native-$lane-t$task-r$rep
t0=$(date +%s)
(cd $S/rig && H509_PI_MODEL=$model timeout 240 /usr/bin/bun pi-real.ts $cell $P "$prompt") > $S/out/native/$cell.out 2> $S/out/native/$cell.err
rc=$?
sleep 6
(cd $S/rig && H509_DATA_ROOT=$S/d/real timeout 40 /usr/bin/bun state.ts $P ws-$lane-$n $(jq -r '.ship,.lint,.kelp' $D/ids.json) $(grep -o 'mem_[0-9a-f]*' $D/heron.txt)) > $S/out/native/$cell.state.json 2>/dev/null
jq -cn --arg cell "$cell" --arg model "$model" --argjson task $task --argjson rep $rep --argjson rc $rc --argjson secs $(( $(date +%s) - t0 )) --arg at "$(date -u +%T)" '{cell:$cell,model:$model,task:$task,rep:$rep,exit:$rc,secs:$secs,ended:$at}' > $S/out/native/$cell.score.json
cat $S/out/native/$cell.out | cut -c1-400
