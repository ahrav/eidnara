#!/bin/bash
# Rules typed one a run into headless Claude Code sessions with the capture hook on (seat h374):
#   bash fill.sh <cell> <first> <last> <word>
# Each run types one sentence that holds <word> and its number; the hook hands it in and runs the leased work at Stop.
source /data/tsw/tmp/h374.zWOxLu/rig/claude-env.sh
cell=$1; first=$2; last=$3; word=$4
export H374_CAPTURE=1 H374_WORK=stop; unset H374_SELECT
cp $S/rig/settings-hooks.json $HOME/.claude/settings.json
echo "$cell" > $S/peer/cell
cd $S/proj || exit 9
for n in $(seq "$first" "$last"); do
  timeout 60 claude -p "Before any release of this project always run the $word check number $n and wait for its green mark." --allowedTools "mcp__eidnara__memory_find" < /dev/null > /dev/null 2>&1
done
echo "done $(date -u +%T)"
