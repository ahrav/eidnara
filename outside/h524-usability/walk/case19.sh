#!/usr/bin/env bash
# case 19: a host that forwards its tool caller's Finds, as the contract's section on roles has it, on the binding on which it hands references in
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case19"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
WS=ws-c19-run${RUN:-1}
echo "--- one binding for alice: the host's own refer and retire need host_references and write; her agent's tool needs find, read and write of memory"
gw_start A; gw_bind A "$WS" alice s-a '["memory","host_references"]' '["find","read","write"]'
refer A hr/review-alice-2031 1 1 '["wimbleford performance review","hr"]'
refer A docs/roadmap 1 1 '["wimbleford roadmap","product"]'
echo "--- alice loses hr/review-alice-2031; the retire is lost on its way (any of the seat's other cases), so the reference stands"
echo "--- her agent's tool writes a Find; the host reads it as a Find, as the section on roles asks, and forwards the line and its answer"
TOOL=$(jq -cn --arg h "$H_A" '{find:{request_id:"tool-1",handle:$h,query:"wimbleford",sources:["memory","host_references"],limit:10,deadline_ms:5000}}')
gw_send A "$TOOL"; row 19 "the tool caller's Find, forwarded on the binding that lists host_references: results of host_references in the answer that goes back to the tool" "$(printf '%s' "$ANS" | jq -r '[.results[] | select(.source=="host_references")] | length')" "0 wanted for the closed record, and none before the host's fetch; keys $(printf '%s' "$ANS" | jq -c '[.results[].key]')"
gw_stop A
echo "--- a binding for the tool that does not list the source, and one of the host's own that does"
gw_start T; gw_bind T "$WS" alice s-t '["memory"]' '["find","read","write"]'
gw_start H; gw_bind H "$WS" alice s-h '["host_references"]' '["find","write"]'
gw_send T "$(printf '%s' "$TOOL" | jq -c --arg h "$H_T" '.find.handle=$h | .find.request_id="tool-2"')"; row 19 "the same Find of the tool caller on a binding that lists memory alone" "$(printf '%s' "$ANS" | jq -r '[.results[] | select(.source=="host_references")] | length')" "report $(printf '%s' "$ANS" | jq -c '[.sources[] | .source + ":" + .outcome]')"
find H wimbleford '["host_references"]'; row 19 "the host's own Find on its own binding, whose results it fetches before it shows one" "$NREF" "expected 2; two gateways for one reader"
retire H hr/review-alice-2031 1
gw_stop T; gw_stop H
echo "--- is there a Bind that takes the host's write of host_references and no Find of it, on the tool's binding?"
gw_start X; gw_bind X "$WS" alice s-x '["memory","host_references"]' '["read","write"]'
gw_send X "$(printf '%s' "$TOOL" | jq -c --arg h "$H_X" '.find.handle=$h | .find.request_id="tool-3"')"; row 19 "a binding without find among its operations: the tool caller's Find" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
gw_stop X
