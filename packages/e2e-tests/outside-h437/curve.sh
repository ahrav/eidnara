#!/bin/sh
# curve.sh <run>: of each task of the seat's lag workflow in the Eidnara arms of a paced run, the wall time since the
# turn that stated its evidence ended, the part of it in which a harness process was alive, and the grade.
d=${1:?the directory of a run}
for age in fresh aged; do
  rec="$d/run/records/invented-harness-$age-eidnara.jsonl"
  [ -f "$rec" ] || continue
  jq -r --arg age "$age" --arg run "$(basename "$d")" --slurpfile rows "$rec" --slurpfile labels "$d/labels.json" '
    .given as $g | ("invented-harness-" + $age + "-eidnara") as $name |
    ([(.steps // [])[] | select(.arm == $name)]) as $steps |
    (.arms[] | select(.means == "eidnara" and .age == $age) | .waits) as $w |
    ($w | map(.turn | split(":") | {s: (.[0] | tonumber), t: (.[1] | tonumber)})) as $at |
    [range(0; $w | length) | select($w[.].kind == "probe")] as $probes |
    range(0; $probes | length) as $n | $probes[$n] as $i | $w[$i] as $task | $at[$i] as $p |
    ([range(0; $w | length) | select($at[.].s == $p.s - 1)]) as $prev |
    select($p.t < 3 and ($prev | length) >= 3) |
    $w[$prev[($prev | length) - 1 - $p.t]] as $said |
    ($said.at_ms + $said.prompt_ms) as $end |
    ([$steps[] | select(.step == "closeSession" and .t0 >= $end)] | first) as $close |
    ([$steps[] | select(.step == "openSession" and .t1 <= $task.at_ms)] | last) as $open |
    ($rows[$n + 1]) as $row | ($labels[0].tasks[$row.task]) as $label |
    [$run, ($g.harness // "opencode"), $g.pace_ms, $g.gap_ms, $g.product_delay_ms, $age, $row.task, (["last","second","third"][$p.t]),
     ($task.at_ms - $end),
     (if $close and $open then (($close.t0 - $end) + ($task.at_ms - $open.t1) | floor) else "-" end),
     (if $close then ($close.t0 - $end | floor) else "-" end),
     (if $row.answer == $label.required then "correct" elif ($label.replaced[$age] | index($row.answer)) then "stale" else "missed" end)] | @tsv' "$d/lag.json"
done
