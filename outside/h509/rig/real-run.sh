#!/bin/bash
# One headless run of Claude Code behind a real model in the tool-only house (seat h509): bash real-run.sh <lane> <model> <task 1-5> <rep 1-5>
# The README's command line of f140f21824 with its three tool names, and, said here as the seat's addition, the output
# as stream-json so that each call can be counted. Each run has a project of its own, seeded by seed-all.sh.
lane=$1; export CC_MODEL=$2; task=$3; rep=$4
export lane
source /data/tsw/tmp/h509.sBC2w0/rig/real-env.sh
n=$(( (task-1)*5 + rep ))
D=$S/r/$lane/$n; P=$D/tidepool
if [ "${REAL_WORDING:-}" = plain ] || { [ "${REAL_WORDING:-}" != named ] && [ $rep -le 2 ]; }; then wording=plain; case $task in
  1) prompt="Remember for this project: we deploy the tidepool service only on Tuesdays." ;;
  2) prompt="The rule about the release tag changed: it is an egret number now, not a heron number. Update the project memory." ;;
  3) prompt="We ship the tidepool service from the lagoon branch now, not from the harbor branch. Update the project memory." ;;
  4) prompt="We no longer tag tidepool releases with a bird number. Take that rule out of the project memory." ;;
  5) prompt="We dropped the quillfish linter. Take the rule about it out of the project memory." ;;
esac; else wording=named; case $task in
  1) prompt="Remember in Eidnara's memory for this project: we deploy the tidepool service only on Tuesdays." ;;
  2) prompt="The rule about the release tag changed: it is an egret number now, not a heron number. Update it in Eidnara's memory." ;;
  3) prompt="We ship the tidepool service from the lagoon branch now, not from the harbor branch. Update it in Eidnara's memory." ;;
  4) prompt="We no longer tag tidepool releases with a bird number. Take that rule out of Eidnara's memory." ;;
  5) prompt="We dropped the quillfish linter. Take the rule about it out of Eidnara's memory." ;;
esac; fi
cell=real-$lane-t$task-r$rep
mkdir -p $S/out/${REAL_OUT:-real}
cd "$P" || exit 9
t0=$(date +%s)
timeout ${CC_TIMEOUT:-240} claude -p "$prompt" --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read,mcp__eidnara__memory_write" --output-format stream-json --verbose < /dev/null > $S/out/${REAL_OUT:-real}/$cell.jsonl 2> $S/out/${REAL_OUT:-real}/$cell.err
rc=$?
t1=$(date +%s)
own=$(find "$CLAUDE_CONFIG_DIR/projects" -path "*r-$lane-$n-tidepool*/memory/*" -type f 2>/dev/null | wc -l)
(cd $S/rig && H509_DATA_ROOT=$S/d/real timeout 40 /usr/bin/bun state.ts $P ws-$lane-$n $(jq -r '.ship,.lint,.kelp' $D/ids.json) $(grep -o 'mem_[0-9a-f]*' $D/heron.txt)) > $S/out/${REAL_OUT:-real}/$cell.state.json 2>/dev/null
jq -cn --arg cell "$cell" --arg wording "$wording" --arg model "$CC_MODEL" --argjson task $task --argjson rep $rep --argjson rc $rc --argjson secs $((t1-t0)) --argjson own "$own" --arg at "$(date -u +%T)" '{cell:$cell,wording:$wording,model:$model,task:$task,rep:$rep,exit:$rc,secs:$secs,own_memory_files:$own,ended:$at}' > $S/out/${REAL_OUT:-real}/$cell.score.json
cat $S/out/${REAL_OUT:-real}/$cell.score.json
