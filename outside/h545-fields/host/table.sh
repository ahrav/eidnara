#!/usr/bin/env bash
# The table of every cell, one line a run. Outside seat h545.
# usage: table.sh <records dir>
rec=$1
echo "build | arm | parts | part bytes | room | stored before | repeat a stored rule | change a stored rule | run | leases | calls | declined | bytes handed out | bytes in on the meter | of them system | of them stored rows | largest call | counted failures | most of one part | hand-outs | found by Find | given up | paused | done | seconds to idle | memories at the end | rules that the model could name as replaced | marks with two results"
echo "--- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | ---"
for f in "$rec"/*.summary.json; do
  jq -r '[(.label | split("-")[0]), .arm, .n, .part_bytes, (.room_bytes // "none"), (.seed_parts // 0), (.repeats // 0), (.corrects // 0), (.label | split("-")[-1]), .leases, .calls, .declined, .bytes_handed_out, .bytes_in_on_the_meter, .of_them_system, .of_them_existing, .largest_call, .counted_failures, .most_failures_of_a_part, .hand_outs, .found_by_find, .rows_given_up, .rows_paused, (if .done then "yes" else "no" end), .seconds_to_idle, (.workspace_show | fromjson | .memories), (if (.corrects // 0) > 0 then .targets_named_by_the_model else "" end), (.marks_with_two_results // "")] | map(tostring) | join(" | ")' "$f"
done | sed 's/^tip /0tip /; s/^a /1a /; s/^b /2b /; s/^c /3c /' | sort -t'|' -k6,6n -k7,7n -k8,8n -k3,3n -k4,4n -k5,5 -k1,1 -k2,2 -k9,9n | sed 's/^[0-3]//'
