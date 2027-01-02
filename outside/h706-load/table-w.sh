#!/bin/bash
# Seat h706: one markdown row for each client soak. usage: table-w.sh <run name>...
S=/data/tsw/tmp/h706.1jT5yo
for n in "$@"; do
  d="$S/out/$n"; f="$d/summary.json"
  t0=$(jq -r 'select(.ev=="connected") | .t' "$d/events.jsonl" 2>/dev/null | head -1)
  deaf=$(jq -r --argjson t0 "${t0:-0}" 'select(.ev=="err" and .unexplained==true) | "\(.w) \(((.t0-$t0)/1000)|floor)"' "$d/events.jsonl" 2>/dev/null | awk '!seen[$1]++ {n++; t = t (n>1 ? ", " : "") $2} END {printf "%d|%s", n, t}')
  if test -f "$f"; then
    jq -r --arg n "$n" --arg deaf "$deaf" '
      def ev(re): ([.events | to_entries[] | select(.key|test(re)) | .value] | add // 0);
      ($deaf|split("|")) as $d |
      "| `\($n)` | \(.chaos|join("+")) | \(.minutes) | \(.workers) x \(.lanes) | \(.sent) | \(.settled) | \($d[0]) of \(.workers) | \($d[1]) | \(ev("^err:.*deadline_expired$")) | \(ev("timeouts_with_both_ends_running")) | \(ev("^connect_failed")) | \(ev("server_busy")) | \(.stops) |"' "$f"
  else
    last=$(grep -h '^{"t"' "$d/soak.log" | tail -n 1)
    echo "| \`$n\` | running | | | $(echo "$last" | jq -r '.sent') | $(echo "$last" | jq -r '.settled') | ${deaf%%|*} | ${deaf##*|} | | | | | |"
  fi
done
