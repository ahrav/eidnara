#!/bin/bash
# One headless run of Claude Code in the tool-only house (seat h460): bash cc-run.sh <lane> <model> <arm> <task> <rep>
# The README's command line, `claude -p "<prompt>" --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read"`,
# with what the seat adds said here: the tools the act needs (a headless run denies what has no approval), and the
# output as `stream-json` so that each tool call can be counted.
# Arms: a = the README's registration and command line alone; b = the README's sentence of advice behind the task in
# the prompt; c = the same sentence in CLAUDE.md at the project's root.
lane=$1; model=$2; arm=$3; task=$4; rep=$5
export CC_MODEL=$model
source /data/tsw/tmp/h460.7n0T02/rig/claude-env.sh
source $S/rig/tasks.sh
export CLAUDE_CONFIG_DIR=$S/l/$lane/ccconf
P=$S/l/$lane/tidepool
cell=cc-$lane-$arm-$task-$rep
mkdir -p $S/out/cc
cd "$P" || exit 9
git reset -q --hard base && git clean -qfdx
# Claude Code's own memory of this project (seat h245's finding): looked at and emptied ahead of each run, so that no
# run is given what an earlier run wrote there.
own=$(find "$CLAUDE_CONFIG_DIR/projects" -path '*/memory/*' -type f 2>/dev/null | wc -l)
find "$CLAUDE_CONFIG_DIR/projects" -path '*/memory/*' -type f -delete 2>/dev/null
prompt=$(task_prompt $task)
[ "$arm" = b ] && prompt="$prompt $ADVICE"
[ "$arm" = c ] && printf '# tidepool\n\n%s\n' "$ADVICE" > CLAUDE.md
ALLOWED="mcp__eidnara__memory_find,mcp__eidnara__memory_read,Read,Glob,Grep,Edit,Write,Bash"
t0=$(date +%s)
timeout ${CC_TIMEOUT:-420} claude -p "$prompt" --allowedTools "$ALLOWED" --output-format stream-json --verbose < /dev/null > $S/out/cc/$cell.jsonl 2> $S/out/cc/$cell.err
rc=$?
t1=$(date +%s)
sc=$(score $task)
ownafter=$(find "$CLAUDE_CONFIG_DIR/projects" -path '*/memory/*' -type f 2>/dev/null | wc -l)
jq -cn --arg cell "$cell" --arg lane "$lane" --arg model "$model" --arg arm "$arm" --arg task "$task" --argjson rep "$rep" --argjson rc $rc --argjson secs $((t1-t0)) --argjson own_before "$own" --argjson own_after "$ownafter" --argjson score "$sc" --arg at "$(date -u +%T)" '{cell:$cell,house:"claude-code",lane:$lane,model:$model,arm:$arm,task:$task,rep:$rep,exit:$rc,secs:$secs,own_memory_files_before:$own_before,own_memory_files_after:$own_after,score:$score,ended:$at}' | tee $S/out/cc/$cell.score.json
