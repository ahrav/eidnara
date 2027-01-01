#!/bin/sh
# tables.sh: every run of outside seat h492 as one line (runs.tsv) and every failed file of a run as one line (failed.tsv).
D=/data/tsw/tmp/h492.ZLDs6F
out=/home/tsw/research/outside/h492/tables
printf 'run\tset\tfiles\tpassed\tfailed\tnot_served\treport_passed\tplant_answered\tanswered_in_place\n' > $out/runs.tsv
printf 'run\tfile\tstep\treason\n' > $out/failed.tsv
for r in $D/runs/*.json; do
  label=$(basename "$r" .json)
  fired=not_counted
  case $label in t-*|t1-*|n24-*|f2-*|proto-leak-build2) fired=0 ;; esac
  [ -f "$D/cache/$label/fired.jsonl" ] && fired=$(wc -l < "$D/cache/$label/fired.jsonl")
  jq -r --arg l "$label" --arg f "$fired" '[$l, (.case_set.digest|.[0:12]), (.cases|length), ([.cases[]|select(.result=="pass")]|length), ([.cases[]|select(.result=="fail")]|length), ([.cases[]|select(.result=="not_served")]|length), .passed, $f, .answered_in_place] | @tsv' "$r" >> $out/runs.tsv
  jq -r '.cases[] | select(.result=="fail") | [.name, (.step|tostring), .reason] | @tsv' "$r" | while IFS="$(printf '\t')" read -r name step reason; do
    file=$(awk -F'\t' -v n="$name" '$1==n {print $2; exit}' $D/names.tsv)
    printf '%s\t%s\t%s\t%s\n' "$label" "$file" "$step" "$reason" >> $out/failed.tsv
  done
done
wc -l $out/runs.tsv $out/failed.tsv
