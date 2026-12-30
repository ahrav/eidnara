#!/bin/sh
# table2-rows.sh <case directories...>: the rows of table 2, one a case.
for dir in "$@"; do
jq -r --arg name "$(basename $dir)" '
  def look: gsub("fused [0-9]+ \\[[^]]*\\], served"; "s") | gsub("terminal 0 \\[\\] lane_unavailable "; "") | gsub("terminal 0 \\[\\] "; "") | gsub(", nothing"; "") | gsub("Q keep: "; "") | gsub(" \\| Q same: "; "/") | gsub(" \\| Q2 theirs: "; "/") | if . == "s/s/s" then "served" elif test("^([a-z_]+)/\\1/\\1$") then split("/")[0] else . end;
  def stat: "\(.record.state // "?")" + (if .admission.state == "admitted" then ", admitted" else ", refused:" + (.admission.reason // "?") end) + (if .progress.blocked then ", " + (.progress.blocked | sub("did not advance: "; "") | .[0:58]) else "" end) + (if (.progress.lag_commits // 0) > 0 then ", lag \(.progress.lag_commits)" else "" end);
  (to_entries | map(select(.key != "seed")) | sort_by(.key | split(" ")[0] | tonumber)) as $steps
  | ($steps | map(select(.key | test(" (remove|damage|load-remove)="))) | map(.key | sub("^[0-9]+ "; "") | sub("^load-"; "") | sub("@[0-9]+$"; "") | sub("^remove="; "") | sub("^damage="; "damage ")) | join(" + ")) as $act
  | ($steps | map(select(.key | test(" q$")) | .value | look)) as $q
  | ($steps | map(select(.key | test(" status$")) | .value | stat)) as $s
  | ($steps | map(select(.key | test(" rebuild=20$")) | .value) | .[1] // "-" | sub("current after [0-9]+ ms"; "current") | sub("not current within 20 s \\(Intent\\)"; "not current in 20 s") | sub("the request answered \\{\"kind\":\"terminal\",\"terminal\":\"not_current\"\\}"; "refused: not_current")) as $rebuild
  | "| `\($name)` | \($act) | \($q | join(" ; ")) | \($s[0] // "-") | \($rebuild) | \($s[-1] // "-") |"
' "$dir/run.json"
done
