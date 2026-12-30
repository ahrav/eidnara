#!/bin/sh
# case-row.sh <case directory>...: one table row a case of a removal or a damage: the act, then at each look what a
# search answered (s = served; else the refusal's reason) and what the status said (record/admission/blocked), and
# how many answers of the probes came back or went missing against the probe before the act.
for dir in "$@"; do
run=$dir/run.json
jq -r --arg name "$(basename $dir)" '
  def look: gsub("fused [0-9]+ \\[[^]]*\\], served"; "s") | gsub("terminal 0 \\[\\] lane_unavailable "; "") | gsub("terminal 0 \\[\\] "; "") | gsub(", nothing"; "") | gsub("Q keep: "; "") | gsub(" \\| Q same: "; "/") | gsub(" \\| Q2 theirs: "; "/") | if . == "s/s/s" then "served" elif test("^([a-z_]+)/\\1/\\1$") then split("/")[0] else . end;
  def stat: "\(.record.state // "?")" + (if .admission.state == "admitted" then ", admitted" else ", refused:" + (.admission.reason // "?") end) + (if .progress.blocked then ", blocked: " + (.progress.blocked | .[0:70]) else "" end) + (if (.progress.lag_commits // 0) > 0 then ", lag \(.progress.lag_commits)" else "" end);
  (to_entries | map(select(.key != "seed")) | sort_by(.key | split(" ")[0] | tonumber)) as $steps
  | ($steps | map(select(.key | test(" (remove|damage|load-remove)="))) | map(.key | sub("^[0-9]+ "; "") | sub("^load-"; "") | sub("@[0-9]+$"; "")) | join(" + ")) as $act
  | ($steps | map(select(.key | test(" q$")) | .value | look)) as $q
  | ($steps | map(select(.key | test(" status$")) | .value | stat)) as $s
  | ($steps | map(select(.key | test(" rebuild=20$")) | .value) | .[1] // "-") as $rebuild
  | "| \($name) | \($act) | \($q | join(" ; ")) | \($s | join(" ; ")) | \($rebuild) |"
' "$run"
done
