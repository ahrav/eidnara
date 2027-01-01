#!/bin/bash
# Seat h487 (outside, use, usability). What a person has to write to get from a comparison report's counts of misses
# by stage to the tasks: the labels held against each record by the rules of docs/evaluator.md ("The scoring of a
# run"): an answer is current where it carries the required value as a whole word (no ASCII letter, digit or `_`
# beside it); a miss is a task with a required value that is not correct; it is lost at the first stage, from the
# label's `entry` on, whose text does not carry the value, and `indeterminate` behind an unseen stage.
# usage: misses.sh <run directory> <labels file>      prints: arm, task, answer, entry, lost at, stage by stage
run=$1; labels=$2
for record in "$run"/records/*.jsonl; do
  arm=$(basename "$record" .jsonl)
  age=$(head -1 "$record" | jq -r .age)
  tail -n +2 "$record" | jq -r --arg arm "$arm" --arg age "$age" --slurpfile labels "$labels" '
    def carries($v): test("(?<![A-Za-z0-9_])" + ($v | gsub("(?<c>[.*+?^${}()|\\[\\]\\\\])"; "\\\(.c)")) + "(?![A-Za-z0-9_])");
    ["capture", "retrieval", "selection", "model_input", "final_action"] as $order
    | . as $row
    | $labels[0].tasks[$row.task] as $label
    | select($label.required != null)
    | select((($row.answer // "") | carries($label.required) | not) or $row.censored != null)
    | ($order | index($label.entry)) as $from
    | [ $order[$from:][] as $stage
        | $row.stages[$stage]
        | if has("unseen") then "unseen" elif (.text | carries($label.required)) then "holds" else "lacks" end ] as $seen
    | ($seen | index("lacks")) as $at
    | (if $at == null then "indeterminate"
       elif ($seen[:$at] | index("unseen")) != null then "indeterminate"
       else $order[$from + $at] end) as $lost
    | ([ $label.replaced[$age][] as $old | select(($row.answer // "") | carries($old)) | $old ] | join(",")) as $stale
    | [$arm, $row.task, ($row.answer // "null"), $label.entry, $lost,
       ([range(0; $seen | length) as $i | "\($order[$from + $i])=\($seen[$i])"] | join(" ")),
       (if $stale == "" then "-" else "stale:" + $stale end)] | @tsv'
done
