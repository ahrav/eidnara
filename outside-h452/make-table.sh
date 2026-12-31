#!/usr/bin/env bash
# Outside seat h452: the seat's table as Markdown, from the steps' own lines (table.tsv of slips.sh) and the
# prototype's verdict on each state (check-states.txt of check-states.ts). Usage: make-table.sh <results> > table.md
set -euo pipefail
RES="$(realpath "$1")"
awk -F'\t' -v states="$RES/check-states.txt" '
BEGIN {
    while ((getline line < states) > 0) { split(line, part, "\t"); proto[part[1]] = part[2] }
    print "| State | The one change | Plan at the default branch | Status of plan, trial, scoring; report | Correctness: fresh `none`, `keyed` ; aged `none`, `keyed` | `stale_answers` | `lost` of `keyed`: fresh ; aged | Fresh against aged, the report\047s line | The prototype\047s plan |"
    print "| --- | --- | --- | --- | --- | --- | --- | --- | --- |"
}
NR > 1 {
    plan = $3
    sub(/^cell h452-own, fresh: none, keyed\/cell h452-own, aged: none, keyed\//, "", plan)
    sub(/\//, "; ", plan); gsub(/ an arm, 5 of them probes/, "", plan)
    ages = $6; sub(/, the words of the tasks/, "", ages)
    if (ages == "equal in time, permissions, model, budget; not equal in evidence") ages = "as the base"
    lost = $10; sub(/;/, " ; ", lost)
    verdict = proto[$1]
    verdict = (verdict == "sound") ? "status 0, no ground" : "status 1: " verdict
    name = $1; sub(/-.*/, "", name)
    printf "| %s | %s | %s | 0, %s, 0; written | %s | %s | %s | %s | %s |\n", name, $2, plan, $4, $7, $8, lost, ages, verdict
}' "$RES/table.tsv"
