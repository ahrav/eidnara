#!/bin/sh
# pertask.sh <run>: of each task of the seat's lag workflow in the Eidnara arms of <run>, the time since the turn that
# stated its evidence ended, how many messages capture held when the task began, and what the answer was.
d=${1:?the directory of a run}
for age in fresh aged; do
  rec="$d/run/records/invented-harness-$age-eidnara.jsonl"
  [ -f "$rec" ] || continue
  jq -r --arg age "$age" --slurpfile rows "$rec" --slurpfile labels "$d/labels.json" '
    .given as $g | (.arms[] | select(.means == "eidnara" and .age == $age) | .waits) as $w |
    ($w | map(.turn | split(":") | {s: (.[0] | tonumber), t: (.[1] | tonumber)})) as $at |
    [range(0; $w | length) | select($w[.].kind == "probe")] as $probes |
    range(0; $probes | length) as $n | $probes[$n] as $i | $w[$i] as $task | $at[$i] as $p |
    # The session before holds the statement: its last turn for the first task of a session, and so on backwards.
    ([range(0; $w | length) | select($at[.].s == $p.s - 1)]) as $prev |
    (if $p.t < 3 and ($prev | length) >= 3 then $w[$prev[($prev | length) - 1 - $p.t]] else null end) as $said |
    ($rows[$n + 1]) as $row | ($labels[0].tasks[$row.task]) as $label |
    [$g.wait, $g.pace_ms, $g.product_delay_ms, $age, $row.task,
     (if $said then ($task.at_ms - $said.at_ms - $said.prompt_ms) else "-" end),
     ($task.waiting // "-"),
     ($row.answer // "none"),
     (if $label.required == null then (if $row.answer == "UNKNOWN" then "correct" else "wrong" end)
      elif $row.answer == $label.required then "correct"
      elif ($label.replaced[$age] | index($row.answer)) then "stale"
      else "missed" end)] | @tsv' "$d/lag.json"
done
