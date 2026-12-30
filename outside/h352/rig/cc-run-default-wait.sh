#!/bin/bash
# One headless run of Claude Code with its own wait for a server (seat h352): bash cc-run-default-wait.sh <cell> <dir> <prompt> [<allowed tools>]
# Prints the time, what the person saw, and the exit status; the scripted model's side stands in peer/logs/<cell>.jsonl.
source /data/tsw/tmp/h352.c4lbc3/rig/claude-env.sh
cell=$1; dir=$2; prompt=$3; allowed=${4:-mcp__eidnara__memory_find,mcp__eidnara__memory_read}
echo "$cell" > $S/peer/cell
cd "$dir" || exit 9
mkdir -p $S/out/cc
echo "== $(date -u +%T) [$cell] in $dir: claude -p \"$prompt\" --allowedTools \"$allowed\""
timeout ${CC_TIMEOUT:-120} claude -p "$prompt" --allowedTools "$allowed" < /dev/null > $S/out/cc/$cell.out 2> $S/out/cc/$cell.err
rc=$?
cat $S/out/cc/$cell.out | cut -c1-600
[ -s $S/out/cc/$cell.err ] && { echo "-- stderr:"; cut -c1-400 $S/out/cc/$cell.err | head -5; }
echo "== $(date -u +%T) [$cell] exit $rc"
