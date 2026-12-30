#!/usr/bin/env bash
# table.sh: one row for each case: id, label, bytes of the request line, what the answer holds, the log's fault,
# the gateway's duration, and whether each returned pointer equals one that was sent (key and revision, decoded).
S=/data/tsw/tmp/h360.eVDwVg; OUT=${OUT:-$S/out}
printf 'case\twhat was sent\trequest bytes\tanswer\tresults\tlog: fault.what\tlog: fault.member\tduration_us\tpointers back as sent\n'
for g in a b c d e f1 f2 g h i j1 j2 k m n o; do
  paste -d '\n' /dev/null > /dev/null
  grep -v '^#' $S/cases/$g.txt > $OUT/$g.requests
  tail -n +2 $OUT/$g/answers.tsv > $OUT/$g.rows
  n=0
  while IFS=$'\t' read -r label bytes answer; do
    n=$((n+1))
    req=$(sed -n "${n}p" $OUT/$g.requests)
    id=${label%% *}; text=${label#* }
    word=$(printf '%s' "$answer" | jq -r 'if .refusal then "refusal: "+.refusal elif .outcome then "outcome: "+.outcome else ([.sources[]|.source+": "+.outcome+(if .freshness then ", "+.freshness else "" end)]|join("; ")) end')
    count=$(printf '%s' "$answer" | jq -r 'if .results then (.results|length|tostring) else "-" end')
    logline=$(grep -F "\"request_id\":\"$id\"" $OUT/$g/gateway.err | head -1)
    [ -z "$logline" ] && logline=$(sed -n "$((n+1))p" $OUT/$g/gateway.err)
    what=$(printf '%s' "$logline" | jq -r '.fault.what // "-"'); member=$(printf '%s' "$logline" | jq -r '.fault.member // (if .fault then "(none)" else "-" end)')
    dur=$(printf '%s' "$logline" | jq -r '.duration_us // "-"')
    back="-"
    if [ "$count" != "-" ] && [ "$count" != "0" ]; then
      printf "%s" "$req" > $OUT/one.req; printf "%s" "$answer" > $OUT/one.ans; back=$($S/bin/back.sh $OUT/one.req $OUT/one.ans)
    fi
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$id" "$text" "$bytes" "$word" "$count" "$what" "$member" "$dur" "$back"
  done < $OUT/$g.rows
done
