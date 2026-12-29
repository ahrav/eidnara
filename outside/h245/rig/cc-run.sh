#!/bin/bash
# One headless run of Claude Code as the README's tool mode section gives it: bash cc-run.sh <cell> <dir> <prompt>
# Prints the time, what the person saw, and the exit status; the scripted model's side stands in peer-a/logs/<cell>.jsonl.
source /data/tsw/tmp/h245.N53wAB/rig/claude-env.sh
cell=$1; dir=$2; prompt=$3
echo "$cell" > $S/peer-a/cell
cd "$dir" || exit 9
mkdir -p $S/out/cc
echo "== $(date -u +%T) [$cell] in $dir: claude -p \"$prompt\" --allowedTools \"mcp__eidnara__memory_find,mcp__eidnara__memory_read\""
timeout ${CC_TIMEOUT:-120} claude -p "$prompt" --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read" < /dev/null > $S/out/cc/$cell.out 2> $S/out/cc/$cell.err
rc=$?
cat $S/out/cc/$cell.out
[ -s $S/out/cc/$cell.err ] && { echo "-- stderr:"; cat $S/out/cc/$cell.err; }
echo "== $(date -u +%T) [$cell] exit $rc"
