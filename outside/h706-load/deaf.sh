#!/bin/bash
# Seat h706: the clients of a run that ended deaf: after their last made connection at least one connection failed and
# none was made again. Prints the count and, for each, the seconds into the run of its first request of the last
# three rounds that no answer reached (20 s ahead of the moment it gave its connection up).
S=/data/tsw/tmp/h706.1jT5yo
for n in "$@"; do
  d="$S/out/$n"
  t0=$(jq -r 'select(.ev=="connected") | .t' "$d/events.jsonl" 2>/dev/null | head -1)
  jq -r --argjson t0 "${t0:-0}" 'select(.ev=="connected" or .ev=="connect_failed" or (.ev=="err" and (.key|test("generation_retired")))) | [.w, .ev, (((.t0 // .t) - $t0)/1000|floor)] | @tsv' "$d/events.jsonl" 2>/dev/null | awk -v n="$n" '
    $2=="connected" { lastc[$1]=NR; fails[$1]=0; gave[$1]="" }
    $2=="err" { if (gave[$1]=="") gave[$1]=$3 }
    $2=="connect_failed" { fails[$1]++ ; if (gave[$1]=="") gave[$1]=$3 }
    END { c=0; t=""; for (w in fails) if (fails[w]>0) { c++; t = t (t==""?"":", ") (gave[w]-20) } ; printf "%s\t%d\t%s\n", n, c, t }'
done
