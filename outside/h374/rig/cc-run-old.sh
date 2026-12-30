#!/bin/bash
# One headless run of the older Claude Code 2.1.200, which the hook.s inner run uses too (seat h374): bash cc-run-old.sh <cell> <dir> <prompt> [<allowed tools>]
# CC_EXTRA holds further arguments of the client, as --continue. CC_STDIN names a file given as standard input in
# place of /dev/null. Prints the time, what the person saw and the exit status; the scripted model's side stands in
# peer/logs/<cell>.jsonl and the hook's in hooklog/<cell>.jsonl.
source /data/tsw/tmp/h374.zWOxLu/rig/claude-env.sh; export PATH=/opt/node/line-24/bin:$S/i/node_modules/.bin:$S/cc-old/node_modules/.bin:/usr/local/bin:/usr/bin:/bin
cell=$1; dir=$2; prompt=$3; allowed=${4:-mcp__eidnara__memory_find,mcp__eidnara__memory_read}
echo "$cell" > $S/peer/cell
cd "$dir" || exit 9
mkdir -p $S/out/cc
t0=$(date +%s%3N)
echo "== $(date -u +%T) [$cell] in $dir: claude -p \"$prompt\" ${CC_EXTRA:-} --allowedTools \"$allowed\""
if [ -n "$prompt" ]; then
  CLAUDE_CODE_MCP_STARTUP_WAIT_MS=20000 timeout ${CC_TIMEOUT:-180} claude -p "$prompt" ${CC_EXTRA:-} --allowedTools "$allowed" < ${CC_STDIN:-/dev/null} > $S/out/cc/$cell.out 2> $S/out/cc/$cell.err
else
  CLAUDE_CODE_MCP_STARTUP_WAIT_MS=20000 timeout ${CC_TIMEOUT:-180} claude -p ${CC_EXTRA:-} --allowedTools "$allowed" < ${CC_STDIN:-/dev/null} > $S/out/cc/$cell.out 2> $S/out/cc/$cell.err
fi
rc=$?
t1=$(date +%s%3N)
cat $S/out/cc/$cell.out | cut -c1-600
[ -s $S/out/cc/$cell.err ] && { echo "-- stderr:"; cut -c1-400 $S/out/cc/$cell.err | head -5; }
echo "== $(date -u +%T) [$cell] exit $rc wall_ms=$((t1 - t0))"
