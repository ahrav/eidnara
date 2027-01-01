#!/bin/bash
# Seat h484: one headless run of Gemini CLI 0.74.1 as a plain host of the tool server: bash gm-run.sh <cell> <prompt>
source /data/tsw/tmp/h484.vQjcgy/rig/gm-env.sh
cell=$1; prompt=$2
cd "$S/gmproj" || exit 9
mkdir -p $S/out/gm
for f in in.jsonl out.jsonl err.log; do printf '# cell %s\n' "$cell" >> $S/wire-gm/$f; done
printf '{"cell":"%s"}\n' "$cell" >> $S/peer2/requests.jsonl
echo "== $(date -u +%T) [$cell]: gemini --allowed-mcp-server-names eidnara -p \"$prompt\""
timeout ${GM_TIMEOUT:-120} gemini --allowed-mcp-server-names eidnara -p "$prompt" < /dev/null > $S/out/gm/$cell.out 2> $S/out/gm/$cell.err
rc=$?
sed 's/\x1b\[[0-9;?]*[A-Za-z]//g' $S/out/gm/$cell.out | grep -v '^\s*$' | cut -c1-500 | head -8
[ -s $S/out/gm/$cell.err ] && { echo "-- stderr:"; sed 's/\x1b\[[0-9;?]*[A-Za-z]//g' $S/out/gm/$cell.err | grep -v '^\s*$' | cut -c1-300 | head -6; }
echo "== $(date -u +%T) [$cell] exit $rc"
