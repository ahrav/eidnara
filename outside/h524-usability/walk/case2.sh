#!/usr/bin/env bash
# case 2: the order a person tries first, `end` ahead of `retire`, and the documented way back
# case 3: a grant behind a `retire`
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case2"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
WS=ws-c2-run${RUN:-1}; SRC='["memory","host_references"]'; OPS='["find","read","write","end"]'
gw_start A; gw_bind A "$WS" alice s-a "$SRC" "$OPS"
refer A docs/plan-8 2 1 '["vintelmarsh budget","team north"]'
refer A docs/plan-9 1 1 '["vintelmarsh roster","team north"]'
find A vintelmarsh '["host_references"]'; row 2 "alice finds two records granted to her" "$NREF" "expected 2"
echo "--- the host takes the source from alice: end first (section End), then the retires"
end_ A host_references
find A vintelmarsh '["host_references"]'; row 2 "alice behind end of host_references, same gateway: Find" "$NREF" "report $(printf '%s' "$ANS" | jq -c '.sources')"
retire A docs/plan-8 2; row 2 "retire behind the end, same gateway: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
gw_stop A
echo "--- alice's next session: the host binds a new gateway for her"
gw_start A2; gw_bind A2 "$WS" alice s-a2 "$SRC" "$OPS"
find A2 vintelmarsh '["host_references"]'; row 2 "alice on a new gateway behind end (no retire settled): Find" "$NREF" "0 wanted by O2.4; keys $(printf '%s' "$ANS" | jq -c '[.results[].key]')"
echo "--- the documented way back: the retires that are left, on a new gateway of the same store, workspace identity and principal"
retire A2 docs/plan-8 2
retire A2 docs/plan-9 1
find A2 vintelmarsh '["host_references"]'; row 2 "alice behind the retires sent on the new gateway" "$NREF" "expected 0"
echo "--- case 3: a grant behind a retire"
refer A2 docs/plan-8 2 1 '["vintelmarsh budget","team north"]'; row 3 "regrant, refer at the order of the first hand-in (1): answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
find A2 vintelmarsh '["host_references"]'; row 3 "alice behind that regrant: Find" "$NREF" "1 wanted by the grant"
refer A2 docs/plan-8 2 2 '["vintelmarsh budget","team north"]'; row 3 "regrant, refer at order 2: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
find A2 vintelmarsh '["host_references"]'; row 3 "alice behind the regrant at order 2: Find" "$NREF" "expected 1"
echo "--- a retire at another revision than the one that stands"
retire A2 docs/plan-8 7; row 3 "retire at revision 7 where revision 2 stands: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
find A2 vintelmarsh '["host_references"]'; row 3 "alice behind that retire: Find" "$NREF" "0 wanted by the taking back"
retire A2 docs/plan-8 2; find A2 vintelmarsh '["host_references"]'; row 3 "alice behind the retire at the standing revision" "$NREF" "expected 0"
echo "--- a retire of a key never handed in, and a second retire"
retire A2 docs/never 1; row 3 "retire of a key never handed in: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
retire A2 docs/plan-8 2; row 3 "retire sent again where the key stands retired: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
gw_stop A2
cat "$W"/*.err | jq -c 'del(.duration_us,.wait_us)' > "$W/log-lines.txt"
