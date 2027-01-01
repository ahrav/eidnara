#!/usr/bin/env bash
# case 9: a taking back that arrives while the user's file turns memory off (README, Configuration: memory.enabled)
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case9"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
WS=ws-c9-run${RUN:-1}; SRC='["memory","host_references"]'; OPS='["find","read","write","end"]'
CFG="$XDG_CONFIG_HOME/eidnara/eidnara.jsonc"; mkdir -p "$(dirname "$CFG")"; rm -f "$CFG"
gw_start A; gw_bind A "$WS" alice s-a "$SRC" "$OPS"
refer A docs/layoff 1 1 '["garrowmere staffing plan","board"]'
find A garrowmere '["host_references"]'; row 9 "alice finds the record granted to her" "$NREF" "expected 1"
gw_stop A
echo "--- the user's file turns memory off"
printf '%s\n' '{ "memory": { "enabled": false } }' > "$CFG"; sleep 2
echo "--- alice's access to the record ends: the host binds a gateway for her and sends the retire"
gw_start B; gw_bind B "$WS" alice s-b "$SRC" "$OPS"
retire B docs/layoff 1; row 9 "retire on a binding made while memory is off: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
find B garrowmere '["host_references"]'; row 9 "alice on that binding: Find" "$NREF" "report $(printf '%s' "$ANS" | jq -c '.sources')"
echo "--- the user turns memory on again; no line reaches the host"
rm -f "$CFG"; sleep 2
retire B docs/layoff 1; row 9 "the owed retire sent again on the same gateway, memory on again: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
echo "--- alice's next session: a new gateway"
gw_start C; gw_bind C "$WS" alice s-c "$SRC" "$OPS"
find C garrowmere '["host_references"]'; row 9 "alice on a new gateway, memory on again, the retire still owed: Find" "$NREF" "0 wanted by O2.4; keys $(printf '%s' "$ANS" | jq -c '[.results[].key]')"
retire C docs/layoff 1; row 9 "the owed retire on the new gateway: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
find C garrowmere '["host_references"]'; row 9 "alice behind it" "$NREF" "expected 0"
gw_stop B; gw_stop C
grep -n 'memory' "$XDG_DATA_HOME/.eidnara-coordination/eidnara.log" | tail -3 | cut -c1-200
