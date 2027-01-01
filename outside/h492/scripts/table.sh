#!/bin/sh
# table.sh <label>...: one line a run (counts) and one line a failed file (file, step, the reason's first 150 characters).
D=/data/tsw/tmp/h492.ZLDs6F
for label in "$@"; do
  r=$D/runs/$label.json
  [ -f "$r" ] || { echo "$label: no report"; continue; }
  jq -r --arg l "$label" '[$l, (.cases|length), ([.cases[]|select(.result=="pass")]|length), ([.cases[]|select(.result=="fail")]|length), ([.cases[]|select(.result=="not_served")]|length), .passed] | @tsv' "$r"
  jq -r '.cases[] | select(.result=="fail") | [.name, (.step|tostring), .reason] | @tsv' "$r" | while IFS="$(printf '\t')" read -r name step reason; do
    file=$(awk -F'\t' -v n="$name" '$1==n {print $2}' $D/names.tsv)
    printf '    %s\tstep %s\t%s\n' "$file" "$step" "$(printf '%s' "$reason" | cut -c1-150)"
  done
done
