#!/bin/bash
# One headless run of Claude Code by the README's line of the tool mode's section at f140f21824, with the three tools:
#   bash cc-run.sh <cell> <dir> <prompt>
# Prints the time, what the person saw, and the exit status; the scripted model's side stands in peer-a/logs/<cell>.jsonl.
source /data/tsw/tmp/h509.sBC2w0/rig/claude-env.sh
cell=$1; dir=$2; prompt=$3; [ -n "$H509_CC_CONF" ] && export CLAUDE_CONFIG_DIR=$H509_CC_CONF
echo "$cell" > $S/peer-a/cell
cd "$dir" || exit 9
mkdir -p $S/out/cc
tools=${CC_TOOLS:-mcp__eidnara__memory_find,mcp__eidnara__memory_read,mcp__eidnara__memory_write}
echo "== $(date -u +%T) [$cell] in $dir: claude -p \"$prompt\" --allowedTools \"$tools\""
timeout ${CC_TIMEOUT:-120} claude -p "$prompt" --allowedTools "$tools" < /dev/null > $S/out/cc/$cell.out 2> $S/out/cc/$cell.err
rc=$?
cat $S/out/cc/$cell.out
[ -s $S/out/cc/$cell.err ] && { echo "-- stderr:"; cat $S/out/cc/$cell.err; }
echo "== $(date -u +%T) [$cell] exit $rc"
