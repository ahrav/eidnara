#!/bin/bash
# Seat h484: one headless run of Claude Code in the project: bash cc-run.sh <cell> <prompt> [<allowed tools>]
# Prints the time, what the person saw and the exit status; the scripted model's side stands in peer/logs/<cell>.jsonl
# and the server's lines in wire/. After seat h352's rig.
source /data/tsw/tmp/h484.vQjcgy/rig/cc-env.sh
cell=$1; prompt=$2; allowed=${3:-mcp__eidnara__memory_find,mcp__eidnara__memory_read}
echo "$cell" > $S/peer/cell
cd "$S/proj" || exit 9
mkdir -p $S/out/cc
for f in in.jsonl out.jsonl err.log; do printf '# cell %s\n' "$cell" >> $S/wire/$f; done
echo "== $(date -u +%T) [$cell]: claude -p \"$prompt\" --allowedTools \"$allowed\""
CLAUDE_CODE_MCP_STARTUP_WAIT_MS=20000 timeout ${CC_TIMEOUT:-120} claude -p "$prompt" ${CC_EXTRA:-} --allowedTools "$allowed" < /dev/null > $S/out/cc/$cell.out 2> $S/out/cc/$cell.err
rc=$?
cut -c1-900 $S/out/cc/$cell.out
[ -s $S/out/cc/$cell.err ] && { echo "-- stderr:"; cut -c1-400 $S/out/cc/$cell.err | head -5; }
echo "== $(date -u +%T) [$cell] exit $rc"
