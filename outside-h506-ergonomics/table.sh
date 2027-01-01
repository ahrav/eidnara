#!/bin/bash
# Joins the rows of the run at the tip with the rows of the run at the prototype into one Markdown table, grouped by
# the state of statement O1.3 that each case belongs to. Usage: table.sh <tip.tsv> <prototype.tsv>.
tip=$1; proto=$2
state_of() {
  case "$1" in
    "no match"*|"no term"*) echo "1 no match" ;;
    "memory off"*|"archived"*|"bound while memory is off"*) echo "2 no memory served" ;;
    "partial"*) echo "3 partial coverage" ;;
    "denied"*) echo "4 denied access" ;;
    "unavailable"*|"a Find with a deadline"*|"first of 900"*|"last of 900"*|"match beside unavailable"*) echo "5 unavailability" ;;
    *) echo "0 control" ;;
  esac
}
printf '| State | Case | Answer | Log at the tip | work / wait, us | Log at the prototype |\n| --- | --- | --- | --- | --- | --- |\n'
while IFS=$'\t' read -r name words members times; do
  at_tip=$(awk -F'\t' -v n="$name" '$1 == n { print $3 "\t" $4; exit }' "$tip")
  if [ -n "$at_tip" ]; then tip_members=${at_tip%%$'\t'*}; tip_times=${at_tip#*$'\t'}; else tip_members="not run at the tip"; tip_times="$times (prototype)"; fi
  printf '%s\t| %s | %s | %s | `%s` | %s | `%s` |\n' "$(state_of "$name")" "$(state_of "$name" | cut -d' ' -f2-)" "$name" "$words" "$tip_members" "$tip_times" "$members"
done < "$proto" | sort -s -k1,1n | cut -f2-
