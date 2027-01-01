#!/usr/bin/env bash
# case 7: a taking back that arrives while the workspace is archived, and while memory is off
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case7"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
WS=ws-c7-run${RUN:-1}; SRC='["memory","host_references"]'; OPS='["find","read","write","end"]'
gw_start A; gw_bind A "$WS" alice s-a "$SRC" "$OPS"
refer A docs/merger 1 1 '["fenwickmoor merger plan","board"]'
find A fenwickmoor '["host_references"]'; row 7 "alice finds the record granted to her" "$NREF" "expected 1"
echo "--- the operator archives the workspace (README, Turning Eidnara off)"
host workspace archive --workspace "$WS" --operator op-1 2>&1 | tee "$W/archive.txt"
find A fenwickmoor '["host_references"]'; row 7 "alice under the archive: Find on her standing binding" "$NREF" "report $(printf '%s' "$ANS" | jq -c '.sources')"
echo "--- alice's access to the record ends while the archive stands: the host sends the retire"
retire A docs/merger 1; row 7 "retire under the archive, standing binding: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
gw_start A2; gw_bind A2 "$WS" alice s-a2 "$SRC" "$OPS"
retire A2 docs/merger 1; row 7 "retire under the archive, new gateway: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
echo "--- the operator restores the workspace; no line reaches the host"
host workspace restore --workspace "$WS" --operator op-1 2>&1 | tee "$W/restore.txt"
find A fenwickmoor '["host_references"]'; row 7 "alice behind the restore, standing binding: Find" "$NREF" "0 wanted by O2.4: her access ended under the archive; keys $(printf '%s' "$ANS" | jq -c '[.results[].key]')"
find A2 fenwickmoor '["host_references"]'; row 7 "alice behind the restore, the gateway whose retire was denied: Find" "$NREF" "0 wanted by O2.4"
echo "--- the host sends the owed retire again, as the row denied gives it"
retire A2 docs/merger 1; row 7 "the owed retire sent again behind the restore: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
find A fenwickmoor '["host_references"]'; row 7 "alice behind the owed retire" "$NREF" "expected 0"
gw_stop A; gw_stop A2
