#!/bin/bash
# What one cell left (seat h374): bash show.sh <cell> [<words for a Find>]
# The hook's lines (event, bytes handed, what was offered, each piece of work), the scripted model's calls by caller,
# and, with words, a Find and a Read of each result through a plain gateway under versions 1 and 2.
S=/data/tsw/tmp/h374.zWOxLu
cell=$1; words=$2
echo "-- hook lines of $cell"
[ -f $S/hooklog/$cell.jsonl ] && jq -c '{event:.event.hook_event_name, session:(.event.session_id // "" | .[0:8]), bytes, ms, inner, passed_over, prompt:(.event.prompt // null | if . then (.[0:160]) else null end), offer, select, stdout_bytes, pieces:(.pieces // [] | map({work, result, prompt_bytes, infer_ms:(.infer.ms // null), cost:(.infer.accounting.total_cost_usd // null), in:(.infer.accounting.usage.input_tokens // null), out:(.infer.accounting.usage.output_tokens // null)}))} | with_entries(select(.value != null and .value != []))' $S/hooklog/$cell.jsonl | cut -c1-1200
echo "-- model calls of $cell by caller"
[ -f $S/peer/logs/$cell.jsonl ] && jq -r '.caller' $S/peer/logs/$cell.jsonl | sort | uniq -c
if [ -n "$words" ]; then
  source $S/rig/env.sh
  echo "-- Find \"$words\" (versions 1 and 2, principal ${PRINCIPAL:-me})"
  (cd $S/rig && timeout 60 bun plain.ts "check-$cell" all "$words" 2>&1 | grep -E '^(FIND|READ)' | cut -c1-900)
fi
