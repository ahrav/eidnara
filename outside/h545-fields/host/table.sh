#!/usr/bin/env bash
# The table of the cells that `matrix.sh` and `matrix2.sh` ran, one line a run. Outside seat h545.
# usage: table.sh <records dir>
rec=$1
echo "build | arm | parts | part bytes | room | stored before | run | leases | calls | declined | bytes handed out | bytes in on the meter | of them system | of them stored rows | largest call | counted failures | most of one part | hand-outs | found by Find | given up | paused | done | seconds to idle"
echo "--- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | ---"
for f in "$rec"/*.summary.json; do
  jq -r '[(.label | split("-")[0]), .arm, .n, .part_bytes, (.room_bytes // "none"), (.seed_parts // 0), (.label | split("-")[-1]), .leases, .calls, .declined, .bytes_handed_out, .bytes_in_on_the_meter, .of_them_system, .of_them_existing, .largest_call, .counted_failures, .most_failures_of_a_part, .hand_outs, .found_by_find, .rows_given_up, .rows_paused, (if .done then "yes" else "no" end), .seconds_to_idle] | map(tostring) | join(" | ")' "$f"
done | sort -t'|' -k6,6n -k3,3n -k4,4n -k5,5 -k1,1r -k2,2 -k7,7n
