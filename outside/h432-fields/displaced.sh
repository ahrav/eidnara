#!/bin/sh
# Outside seat h432: for each work of the replay file, the rows that the tip's order offers and `Held` does not,
# and the highest place that such a row had in the tip's order (1 is the first row of the ranking).
# usage: sh displaced.sh works.jsonl      (the file that h432_works_of_one_session_for_the_replay wrote)
jq -c 'select(.order=="Ranked" or .order=="Held") | {order, turn, rows: [(.prompt | fromjson | .existing_memories[] | .content)]}' "$1" |
jq -s -r '
  (map(select(.order=="Ranked")) | map({key: (.turn|tostring), value: .rows}) | from_entries) as $ranked
  | map(select(.order=="Held"))
  | map(. as $held | ($ranked[($held.turn|tostring)]) as $tip
      | ($tip | to_entries | map(select(.value as $row | ($held.rows | index($row)) == null))) as $displaced
      | {turn: $held.turn, rows: ($held.rows|length), displaced: ($displaced|length),
         first_place: (if ($displaced|length) > 0 then ($displaced | map(.key) | min + 1) else null end)})
  | (["turn","rows","displaced","first_place_in_the_tips_order"] | join("|")),
    (.[] | [.turn, .rows, .displaced, (.first_place // "-")] | join("|"))'
