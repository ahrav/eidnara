#!/bin/bash
# Seat h297: every finished run's row, as table.ts gives it, into outside-h297/rows.jsonl, and the rows of the
# full-window runs into outside-h297/pressure-rows.txt. Each group is held against its own clean runs.
S=/data/tsw/tmp/h297.dUkrDc
cd /data/tsw/checkout || exit 1
have() { for r in "$@"; do [ -f "$S/runs/$r/done" ] && printf '%s ' "$r"; done; }
rows() { base=$1; shift; runs=$(have "$@"); [ -n "$runs" ] && bun outside-h297/table.ts "$S/runs" "$base" $runs 2>/dev/null; }
day="429 429ra 5031m 503 401 404 quota stall nojson only-x503 only-f503 only-j503 only-r503 slow-x85 slow-x95 slow-f595 slow-f605 slow-j85 slow-j95 slow-r85 slow-r95 slow-a25 slow-a35 p-b1 p-b2 p-429 p-429ra p-5031m p-503 p-401 p-stall q-b1 q-503 q-429 r-b1 r-503 r-only-j r-only-r s-b1 s-503 s-429 s-401 s-nojson s-5031m w-b1 w-503"
short="all-429 all-429ra all-503 all-401 all-404 all-quota all-stall all-nojson s-all-503 all-429ra-2"
hour="h-503 p-h-503 r-h-503 s-h-503"
{
  for p in pi oc; do
    rows $p-b3,$p-b4 $(for k in $day; do printf '%s-%s ' $p $k; done)
    rows $p-sb1,$p-sb2 $(for k in $short; do printf '%s-%s ' $p $k; done)
    rows $p-h-clean $(for k in $hour; do printf '%s-%s ' $p $k; done)
  done
} > outside-h297/rows.jsonl
pressure=""
for p in pi oc; do for b in "" p- q- r- w-; do for k in fp-503 fp-ra fp-429ra fp-404 fp-401 fp-stall three; do pressure="$pressure $p-$b$k"; done; done; done
outside-h297/pressure-table.sh $(have $pressure) > outside-h297/pressure-rows.txt 2>/dev/null
wc -l outside-h297/rows.jsonl outside-h297/pressure-rows.txt
