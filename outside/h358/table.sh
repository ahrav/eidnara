#!/bin/sh
# Outside seat h358: the table of case file by run, from the reports of run-all.sh.
# Usage: table.sh <runs dir> <fixtures dir> <run>...   Prints tab-separated lines: the file, then one cell a run.
# A cell: P pass; n:<source> not served, with the source of the capability it lacks; X the loader's check refuses the
# restated case, so no call of it is sent; F<step> fail at that step, from 0; - the report holds no such case.
set -eu
runs=$1
fixtures=$2
shift 2
printf 'file'
for run in "$@"; do printf '\t%s' "$run"; done
printf '\n'
for file in "$fixtures"/*.json; do
  name=$(jq -r .name "$file")
  printf '%s' "$(basename "$file" .json)"
  for run in "$@"; do
    cell=$(jq -r --arg name "$name" '
      [.cases[] | select(.name == $name)] | if length == 0 then "-" else .[0] |
        if .result == "pass" then "P"
        elif .result == "not_served" then "n:" + .capability.source
        elif .step == null then "X"
        else "F" + (.step | tostring) end end' "$runs/$run.report.json")
    printf '\t%s' "$cell"
  done
  printf '\n'
done
