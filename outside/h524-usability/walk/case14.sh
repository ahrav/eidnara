#!/usr/bin/env bash
# case 14: answers that read as done and are not: a retire answered `changed`; a newer hand-in answered `changed` with the pair that was sent
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case14"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
WS=ws-c14-run${RUN:-1}; SRC='["memory","host_references"]'; OPS='["find","read","write","end"]'
gw_start A; gw_bind A "$WS" alice s-a "$SRC" "$OPS"
echo "--- the record was handed in at revision 2; it has since moved to revision 7 with no new refer (the contract: a new revision alone asks for no new refer)"
refer A docs/salary-bands 2 1 '["ullesthorpe salary bands","hr"]'
echo "--- alice's access ends; the host retires with the record's current revision, takes the answer for settled as the paragraph's sentence lists it, and ends the source"
retire A docs/salary-bands 7; row 14 "retire at the record's current revision 7 (handed in at 2): answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
end_ A host_references
gw_stop A
gw_start A2; gw_bind A2 "$WS" alice s-a2 "$SRC" "$OPS"
find A2 ullesthorpe '["host_references"]'; row 14 "alice on a new gateway behind a retire that answered changed and an end" "$NREF" "0 wanted by O2.4; keys $(printf '%s' "$ANS" | jq -c '[.results[].key]')"
retire A2 docs/salary-bands 2; find A2 ullesthorpe '["host_references"]'; row 14 "alice behind a retire of the pair that changed named" "$NREF" "expected 0"
echo "--- a field that the host no longer permits, taken back by a newer hand-in whose order was not raised"
refer A2 docs/board-pack 3 1 '["ullesthorpe board pack","yarnscombe acquisition"]'
refer A2 docs/board-pack 3 1 '["ullesthorpe board pack"]'; row 14 "newer hand-in without the field, order left at 1: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)') (the pair sent was docs/board-pack, 3)"
find A2 yarnscombe '["host_references"]'; row 14 "alice asks for the word of the field that was to go" "$NREF" "0 wanted; keys $(printf '%s' "$ANS" | jq -c '[.results[].key]')"
refer A2 docs/board-pack 3 2 '["ullesthorpe board pack"]'; find A2 yarnscombe '["host_references"]'; row 14 "the same behind the hand-in at order 2" "$NREF" "expected 0"
gw_stop A2
