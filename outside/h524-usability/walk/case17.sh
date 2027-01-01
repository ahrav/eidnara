#!/usr/bin/env bash
# case 17: single sentences of the contract on references, each tried once
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case17"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
WS=ws-c17-run${RUN:-1}; SRC='["memory","host_references"]'; OPS='["find","read","write","end"]'
gw_start A; gw_bind A "$WS" alice s-a "$SRC" "$OPS"
refer A archive/ledger-2031 41 1 '["oxenthwaite accounts"]'
echo "--- a Read of the source"
nextid; gw_send A "$(jq -cn --arg id "$ID" --arg h "$H_A" '{read:{request_id:$id,handle:$h,source:"host_references",key:"archive/ledger-2031",revision:41,deadline_ms:5000}}')"; row 17 "Read of a reference: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
echo "--- what a Find matches: a word of a field, a word of the key, the revision"
find A oxenthwaite '["host_references"]'; row 17 "Find for a word of a field" "$NREF" "expected 1"
find A ledger '["host_references"]'; row 17 "Find for a word of the key that no field holds (ledger)" "$NREF" "the contract: key, revision or fields hold a term"
find A 2031 '["host_references"]'; row 17 "Find for the number in the key (2031)" "$NREF" "-"
find A 41 '["host_references"]'; row 17 "Find for the revision (41)" "$NREF" "-"
echo "--- the one that stands, sent again equal in every member"
refer A archive/ledger-2031 41 1 '["oxenthwaite accounts"]'; row 17 "the standing refer sent again, equal in every member: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
echo "--- a reference with no field"
refer A archive/minutes-2030 1 1 '[]'; row 17 "refer with an empty list of fields: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
find A minutes '["host_references"]'; row 17 "Find for a word of that key" "$NREF" "-"
echo "--- a retire sent again behind a later refer of the same revision (a late line of an earlier taking back)"
RET=$(jq -cn --arg h "$H_A" '{write:{request_id:"late-1",handle:$h,source:"host_references",write_id:"wid-take-back-1",deadline_ms:5000,retire:{key:"archive/ledger-2031",revision:41}}}')
gw_send A "$RET"
refer A archive/ledger-2031 41 2 '["oxenthwaite accounts"]'; find A oxenthwaite '["host_references"]'; row 17 "alice, granted again at order 2" "$NREF" "expected 1"
gw_send A "$(printf '%s' "$RET" | jq -c '.write.request_id="late-2"')"; row 17 "the first retire's line sent again, same write_id: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
find A oxenthwaite '["host_references"]'; row 17 "alice behind the late line" "$NREF" "1 wanted by the second grant; the contract: a write_id is correlation alone"
echo "--- a retire of a key that stands retired, at another revision"
retire A archive/ledger-2031 99; row 17 "retire at revision 99 of a key that stands retired: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
echo "--- a field that the scanner reads as a secret, in a newer hand-in over fields that stand"
refer A archive/vault-note 1 1 '["oxenthwaite vault rota","steward list"]'
refer A archive/vault-note 1 2 "$(jq -cn '["oxenthwaite vault rota", ("token ghp_" + ("aB3dE6gH9" * 4))]')"; row 17 "newer hand-in whose field holds a made-up token: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
find A steward '["host_references"]'; row 17 "Find for a word of the earlier fields behind it" "$NREF" "the contract: a reference that stands under the key stays as it was"
gw_stop A
