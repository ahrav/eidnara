#!/bin/bash
# One headless run of Claude Code behind a real model with a prompt of the caller's (seat h509, the lead's questions):
#   bash q-run.sh <lane> <model> <n> <out dir name> <cell> <prompt>
# The README's command line with its three tool names, and stream-json so that each call can be counted.
export lane=$1; export CC_MODEL=$2; n=$3; out=$4; cell=$5; prompt=$6
source /data/tsw/tmp/h509.sBC2w0/rig/real-env.sh
D=$S/r/$lane/$n; P=$D/tidepool
mkdir -p $S/out/$out
cd "$P" || exit 9
t0=$(date +%s)
timeout ${CC_TIMEOUT:-300} claude -p "$prompt" --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read,mcp__eidnara__memory_write" --output-format stream-json --verbose < /dev/null > $S/out/$out/$cell.jsonl 2> $S/out/$out/$cell.err
rc=$?
t1=$(date +%s)
own=$(find "$CLAUDE_CONFIG_DIR/projects" -path "*r-$lane-$n-tidepool*/memory/*" -type f 2>/dev/null | wc -l)
(cd $S/rig && H509_DATA_ROOT=$S/d/real timeout 40 /usr/bin/bun state.ts $P ws-$lane-$n $(jq -r '.ship,.lint,.kelp' $D/ids.json) $(grep -o 'mem_[0-9a-f]*' $D/heron.txt)) > $S/out/$out/$cell.state.json 2>/dev/null
jq -cn --arg cell "$cell" --arg wording custom --arg model "$CC_MODEL" --argjson task 0 --argjson rep $n --argjson rc $rc --argjson secs $((t1-t0)) --argjson own "$own" --arg at "$(date -u +%T)" '{cell:$cell,wording:$wording,model:$model,task:$task,rep:$rep,exit:$rc,secs:$secs,own_memory_files:$own,ended:$at}' > $S/out/$out/$cell.score.json
cat $S/out/$out/$cell.score.json
