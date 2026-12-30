#!/bin/sh
# status-row.sh <case directories...>: one row a case: the act, and at each look what a search answered and what
# the status said of the record and the admission.
for dir in "$@"; do
jq -r --arg name "$(basename $dir)" '
  def look: gsub("fused [0-9]+ \\[[^]]*\\], served"; "s") | gsub("terminal 0 \\[\\] lane_unavailable "; "") | gsub("terminal 0 \\[\\] "; "") | gsub(", nothing"; "") | gsub("Q keep: "; "") | gsub(" \\| Q same: "; "/") | gsub(" \\| Q2 theirs: "; "/") | if . == "s/s/s" then "served" elif test("^([a-z_]+)/\\1/\\1$") then split("/")[0] else . end;
  def stat: "\(.record.state // "?")" + (if .admission.state == "admitted" then ", admitted" else ", refused:" + (.admission.reason // "?") end);
  (to_entries | map(select(.key != "seed")) | sort_by(.key | split(" ")[0] | tonumber)) as $steps
  | ($steps | map(select(.key | test(" (remove|damage)=| wait=10$"))) | map(.key | sub("^[0-9]+ "; "") | sub("^remove="; "") | sub("^damage="; "damage ") | sub("^wait=10$"; "nothing")) | join(" + ")) as $act
  | [ $steps[] | select(.key | test(" q$| status$")) | if (.key | test(" q$")) then (.value | look) else "[" + (.value | stat) + "]" end ] as $looks
  | "| `\($name)` | \($act) | \($looks | join(" ") ) |"
' "$dir/run.json"
done
