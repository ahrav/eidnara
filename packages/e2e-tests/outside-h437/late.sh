#!/bin/sh
# late.sh <run>: of each task of an Eidnara record that has a value and whose capture text lacks it, whether a later
# row's capture text holds it: the statement was stored behind the task, so the miss is a late one and no lost one.
d=${1:?the directory of a run}
for age in fresh aged; do
  rec="$d/run/records/invented-harness-$age-eidnara.jsonl"
  [ -f "$rec" ] || continue
  jq -r --arg age "$age" --arg run "$(basename "$d")" --slurpfile rows "$rec" '
    def carries($text; $value): ($text // "") | test("(?<![A-Za-z0-9_])" + ($value | gsub("(?<c>[.+*?^${}()|\\[\\]\\\\])"; "\\\(.c)")) + "(?![A-Za-z0-9_])");
    .tasks as $labels | [$rows[] | select(.task)] as $r |
    [range(0; $r | length) as $i | $r[$i] as $row | $labels[$row.task] as $label |
      select($label.required != null and ($row.stages.capture.text != null) and (carries($row.stages.capture.text; $label.required) | not)) |
      {task: $row.task, later: ([range($i + 1; $r | length) | select(carries($r[.].stages.capture.text; $label.required))] | first // null)}] as $missing |
    [$run, $age, ($missing | length), ([$missing[] | select(.later != null)] | length),
     ([$missing[] | select(.later == null) | .task] | join(","))] | @tsv' "$d/labels.json"
done
