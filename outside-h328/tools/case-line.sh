#!/bin/sh
# case-line.sh <case directory> [out]: one case of a removal or a damage in a few lines: what was done, what a search
# answered at each look (served, or the refusal's words), what the operator's status said, and how the probes differ
# from the one before the act.
dir=$1; out=${2:-run}
run=$dir/$out.json
echo "== $(basename $dir)"
jq -r '
  def short: gsub("fused [0-9]+ \\[[^]]*\\], served"; "served") | gsub("terminal 0 \\[\\] "; "") | gsub(", nothing"; "") | gsub("fused 0 \\[\\]"; "fused 0");
  to_entries[] | select(.key != "seed")
  | if (.key | test(" (remove|damage|load-remove)=")) then "  act    \(.key | sub("^[0-9]+ "; "")): \(.value)"
    elif (.key | test(" q$")) then "  search \(.key | sub(" q$"; "")): \(.value | short)"
    elif (.key | test(" status$")) then "  status \(.key | sub(" status$"; "")): record \(.value.record.state // .value.kind)/\(.value.record.attempt_id // "-"), admission \(.value.admission.state // "-")\(if .value.admission.reason then ":" + .value.admission.reason else "" end), blocked \(.value.progress.blocked // "null"), lag \(.value.progress.lag_commits // "null")"
    elif (.key | test(" (rebuild|restart|inside|wait|settle)")) then "  step   \(.key | sub("^[0-9]+ "; "")): \(.value | tostring | .[0:160])"
    else empty end
' "$run" | sort -t' ' -k4,4n -s | cut -c1-420
for phase in removed rebuilt restarted; do
  if jq -e --arg p "$phase" 'to_entries | map(select(.key | endswith("probe=" + $p))) | length > 0' "$run" > /dev/null 2>&1; then
    $(dirname $0)/compare.sh "$run" before $phase | sed 's/^/  probe  /' | cut -c1-260 | head -${3:-6}
  fi
done
grep 'daemon: search' "$dir/$out.stderr" | cut -c22-260 | sed 's/^/  log    /' | tail -6
