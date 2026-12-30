#!/bin/bash
# Seat h297: the rows of the result's tables. Usage: final-table.sh <baseline,baseline> <run>...
# Each cell: requests while the refusal stood + requests behind the provider's return.
S=/data/tsw/tmp/h297.dUkrDc
cd /data/tsw/checkout || exit 1
base=$1; shift
bun outside-h297/table.ts "$S/runs" "$base" "$@" 2>/dev/null | jq -r '
  def cell(p): "\(.before[p].total // 0)+\(.after[p].total // 0)";
  def slow: . as $r | ($r.run);
  "| \(.run) | \(if .refuse then "\(.refuse.kind) \(.refuse.scope)\(if .refuse.forMs then " \(.refuse.forMs/1000|floor) s" else "" end)\(if .refuse.ms then " \(.refuse.ms/1000) s" else "" end)" else "none" end) | \(cell("capture_extraction")) | \(cell("history_summarizer_fold")) | \(cell("judging_run_sorting")) | \(cell("session_review")) | \(cell("context_researcher")) | \(.ownTotal) | \(.factor) | \(.turnMaxMs) | \(.end.rulesStored // "-")/\(.recovered.rulesStored // "-") | \(.exit) |"'
