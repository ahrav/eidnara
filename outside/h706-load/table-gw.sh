#!/bin/bash
# Seat h706: one markdown row for each gateway soak whose summary stands. usage: table-gw.sh <run name>...
S=/data/tsw/tmp/h706.1jT5yo
for n in "$@"; do
  f="$S/out/$n/summary.json"
  test -f "$f" || { echo "| \`$n\` | not ended | | | | | | | | |"; continue; }
  jq -r --arg n "$n" '
    def s(k): (.stat[k] // 0);
    def sum(re): ([.stat | to_entries[] | select(.key|test(re)) | .value] | add // 0);
    (.maxMs | to_entries | max_by(.value.ms)) as $m |
    "| `\($n)` | \(.minutes) | \(.gateways) | \(.sent) | \(.answered) | \(sum("\\.ENDED$")) | \(s("answers_twice")) | \(s("answers_stray")) | \(.anomalies) | \(sum("unavailable")) | \(sum("deadline")) | \(sum("\\.late$")) | \($m.value.ms) ms, \($m.key), \($m.value.note) | \(s("chaos.stops")) | \(s("chaos.kills")) | \(sum("^(L\\.)?bind\\.bound$")) / \(sum("^(L\\.)?bind\\.refusal")) | \(.census.records) / \(.census.live) / \(.census.retired) | \(.census.find_one_ok) / \(.census.find_zero_ok) / \(.census.wrong_count) / \(.census.find_not_complete) | \(.census.writes_left_open) | \(.census.workspace_show | fromjson | .memories) |"' "$f"
done
