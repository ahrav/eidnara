#!/usr/bin/env bash
# case 9b: memory turned off while the reader's binding stands; the taking back on that binding, on a new one, and the rule of case 15
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case9b"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
WS=ws-c9b-run${RUN:-1}; SRC='["memory","host_references"]'; OPS='["find","read","write","end"]'
CFG="$XDG_CONFIG_HOME/eidnara/eidnara.jsonc"; mkdir -p "$(dirname "$CFG")"; rm -f "$CFG"
gw_start A; gw_bind A "$WS" alice s-a "$SRC" "$OPS"
refer A docs/layoff 1 1 '["thistlewick staffing plan","board"]'
refer A docs/bonus 1 1 '["thistlewick bonus pool","board"]'
printf '%s\n' '{ "memory": { "enabled": false } }' > "$CFG"; sleep 2
echo "--- memory is off now; alice's binding was made while it was on"
find A thistlewick '["host_references"]'; row 9b "alice on a binding made before memory was turned off: Find" "$NREF" "report $(printf '%s' "$ANS" | jq -c '.sources')"
retire A docs/layoff 1; row 9b "retire on that standing binding, memory off: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
gw_start B; gw_bind B "$WS" alice s-b "$SRC" "$OPS"
retire B docs/bonus 1; row 9b "retire of the second key on a gateway bound while memory is off: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
end_ B host_references; row 9b "end of host_references on that gateway: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
end_ A host_references; row 9b "end of host_references on the standing binding: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
rm -f "$CFG"; sleep 2
echo "--- memory is on again"
find A thistlewick '["host_references"]'; row 9b "alice on the standing binding whose source the host ended" "$NREF" "expected 0; report $(printf '%s' "$ANS" | jq -c '.sources')"
gw_start C; gw_bind C "$WS" alice s-c "$SRC" "$OPS"
retire C docs/bonus 1; row 9b "the owed retire, first line of alice's next binding: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
find C thistlewick '["host_references"]'; row 9b "alice's first Find on that binding" "$NREF" "expected 0"
gw_stop A; gw_stop B; gw_stop C
