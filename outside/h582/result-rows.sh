#!/bin/bash
# Outside seat h582: the rows of the result table from a run's table.tsv: id, case, the answer's word, and the members
# of the gateway's log line. Usage: result-rows.sh <table.tsv> <id pattern>
awk -F'\t' -v pat="$2" '$1 ~ pat' "$1" | while IFS=$'\t' read -r id name answer log; do
  if printf '%s' "$answer" | jq -e . > /dev/null 2>&1; then
    word=$(printf '%s' "$answer" | jq -r 'if has("results") then "\(.results|length) result(s); " + (.sources|map(.outcome + (if .gap then " (" + .gap + ")" else "" end) + (if .freshness then ", " + .freshness else "" end))|join("; ")) elif has("handle") then "bound" else (.outcome // .refusal) + (if .key then " " + .key + " r" + (.revision|tostring) else "" end) end')
  else word=$answer; fi
  log=${log//:N/:0}
  if printf '%s' "$log" | jq -e . > /dev/null 2>&1; then
    members=$(printf '%s' "$log" | jq -r '[.outcome, (if .form then "form " + .form else empty end), (if .unkept then "unkept " + .unkept else empty end), (if .fault then "fault " + (.fault|tojson) else empty end)] | join(", ")')
  else members=$log; fi
  printf '| %s | %s | `%s` | %s |\n' "$id" "$name" "$word" "$members"
done
