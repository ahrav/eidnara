#!/usr/bin/env bash
# case 10: the host that lost its own list of keys, with a whole principal's access ended (erin, the references that case 5 left standing)
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case10"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
SRC='["memory","host_references"]'; OPS='["find","read","write","end"]'
WS1=ws-c5-n1000-run1; WS2=ws-c5-n1000-run2
echo "--- what the operator's read command says of the two workspaces"
host workspace show --workspace "$WS1" 2>&1 | tee "$W/show-1.txt"; host workspace show --workspace "$WS2" 2>&1 | tee "$W/show-2.txt"
gw_start E; gw_bind E "$WS1" erin s-e "$SRC" "$OPS"
echo "--- a Find with no term, and one for a word of the second field"
find E "" '["host_references"]' 32; row 10 "host without its list: Find with an empty query" "$NREF" "report $(printf '%s' "$ANS" | jq -c '.sources')"
find E "team north" '["host_references"]' 32; row 10 "host without its list: Find for words of a field that every hand-in held" "$NREF" "32 is the limit; report $(printf '%s' "$ANS" | jq -c '.sources')"
echo "--- the loop the contract gives: retire each pair that a Find names, ask again, until a Find returns none"
QUIET=1; finds=0; retires=0; changed=0; t0=$(date +%s%N)
while :; do
    find E "dorvanquay" '["host_references"]' 32; finds=$((finds + 1))
    [ "$NREF" = 0 ] && break
    while IFS=$'\t' read -r k rev; do retire E "$k" "$rev"; retires=$((retires + 1)); printf '%s' "$ANS" | grep -q '"written"' || changed=$((changed + 1)); done < <(printf '%s' "$ANS" | jq -r '.results[] | [.key, .revision] | @tsv')
    [ "$finds" -gt 40 ] && break
done
t1=$(date +%s%N); unset QUIET
row 10 "the loop until a Find returns none: Finds, retires, answers other than written, seconds" "$NREF" "$finds Finds, $retires retires, $changed not written, $(awk -v a="$t0" -v b="$t1" 'BEGIN{printf "%.1f", (b-a)/1e9}') s, one line at a time"
gw_stop E
echo "--- the operator's way for the second workspace: delete-memory (README, Deleting one project's memory)"
gw_start F; gw_bind F "$WS2" erin s-f "$SRC" "$OPS"
find F dorvanquay '["host_references"]' 32; row 10 "erin in the second workspace ahead of the delete" "$NREF" "32 is the limit"
host workspace delete-memory --workspace "$WS2" --operator op-1 2>&1 | tee "$W/delete.txt"
find F dorvanquay '["host_references"]' 32; row 10 "erin behind the operator's delete" "$NREF" "expected 0"
refer F rec/900 1 1 '["dorvanquay record 900","team north"]'; row 10 "a record still granted, handed in again behind the delete at its old order 1: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
refer F rec/900 1 2 '["dorvanquay record 900","team north"]'; row 10 "the same at order 2: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
refer F rec/100 1 1 '["dorvanquay record 100","team north"]'; row 10 "a record retired before the delete (rec/100), handed in again at order 1: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
gw_stop F
