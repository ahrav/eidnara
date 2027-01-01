#!/usr/bin/env bash
# case 8: the same reference asked for by other roads: version 1, a reach from another workspace, the tool mode; and the order at its bound
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case8"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
WS=ws-c8-run${RUN:-1}; SRC='["memory","host_references"]'; OPS='["find","read","write","end","reach"]'
gw_start A; gw_bind A "$WS" alice s-a "$SRC" "$OPS"
refer A docs/atlas 1 1 '["pellworthy atlas","survey"]'
find A pellworthy '["host_references"]'; row 8 "alice, version 2, finds the record granted to her" "$NREF" "expected 1"
echo "--- version 1 alone"
gw_start V1; gw_bind V1 "$WS" alice s-v1 "$SRC" '["find","read"]' '[1]'
find V1 pellworthy '["host_references"]'; row 8 "alice on a binding of version 1: Find of host_references" "$NREF" "report $(printf '%s' "$ANS" | jq -c '.sources // .')"
gw_stop V1
echo "--- alice in another workspace that reaches this one's memory by an alias"
gw_start R; gw_bind R "ws-c8-other-run${RUN:-1}" alice s-r '["memory","host_references","team"]' "$OPS"
nextid; gw_send R "$(jq -cn --arg id "$ID" --arg h "$H_R" --arg ws "$WS" '{reach:{request_id:$id,handle:$h,sources:[{source:"team",workspace:$ws}]}}')"
find R pellworthy '["memory","host_references","team"]'; row 8 "alice in another workspace that reaches this one by an alias: Find over memory, host_references and the alias" "$NREF" "expected 0: a reach carries memory alone; report $(printf '%s' "$ANS" | jq -c '[.sources[] | .source + ":" + .outcome]')"
gw_stop R
echo "--- the tool mode (README, The gateway's tool mode)"
BIND=$(jq -cn --arg ws "$WS" '{request_id:"launch",versions:[1,2],workspace:$ws,principal:"alice",host_session:"tools-1",sources:["memory","host_references"],operations:["find","read","write"]}')
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"h524","version":"0"}}}' '{"jsonrpc":"2.0","method":"notifications/initialized"}' '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"memory_find","arguments":{"query":"pellworthy","sources":["host_references"],"limit":5}}}' | host gateway --tools "$BIND" > "$W/tools.out" 2> "$W/tools.err"; echo "tool mode exit $?"
jq -c 'select(.id==2) | [.result.tools[].name]' "$W/tools.out"; jq -c 'select(.id==3)' "$W/tools.out" | cut -c1-600
echo "--- the order at its bound"
refer A docs/pier 1 9007199254740991 '["pellworthy pier","survey"]'; row 8 "refer at order 2^53-1: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
retire A docs/pier 1
refer A docs/pier 1 9007199254740991 '["pellworthy pier","survey"]'; row 8 "regrant of that key behind its retire, same order (none is higher): answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
refer A docs/pier 2 9007199254740992 '["pellworthy pier","survey"]'; row 8 "regrant at order 2^53: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
find A pier '["host_references"]'; row 8 "alice, regranted the record: Find" "$NREF" "1 wanted by the grant; no hand-in of this key can stand again for this principal while the store stands"
gw_stop A
