#!/usr/bin/env bash
# case 6: fifteen readers hold a session each; the host must take a record back from a sixteenth principal whose session is closed
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case6"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
WS=ws-c6-run${RUN:-1}; SRC='["memory","host_references"]'; OPS='["find","read","write","end"]'
echo "--- zed is granted one record while his session is open; then his session closes (the host ends his gateway)"
gw_start Z; gw_bind Z "$WS" zed s-z "$SRC" "$OPS"
refer Z hr/review-zed 1 1 '["marlowfen review","hr"]'
find Z marlowfen '["host_references"]'; row 6 "zed finds the record granted to him" "$NREF" "expected 1"
gw_stop Z
echo "--- fifteen other readers open a session each"
QUIET=1
for i in $(seq 1 15); do gw_start "R$i"; gw_bind "R$i" "$WS" "reader-$i" "s-r$i" "$SRC" "$OPS"; printf 'R%s: %s\n' "$i" "$(printf '%s' "$ANS" | jq -c '{version,refusal}')"; done
unset QUIET
echo "--- zed's access to the record ends now: the host needs a binding of zed's to send the retire"
t0=$(date +%s%N)
gw_start Z2; gw_bind Z2 "$WS" zed s-z2 "$SRC" "$OPS"
t1=$(date +%s%N)
row 6 "Bind of a gateway for zed's retire while fifteen gateways are bound: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id,.handle,.capabilities)') after $(( (t1 - t0) / 1000000 )) ms"
retire Z2 hr/review-zed 1; row 6 "the retire on that gateway: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
gw_stop Z2
echo "--- one reader's session ends; the host tries again"
gw_stop R15
gw_start Z3; gw_bind Z3 "$WS" zed s-z3 "$SRC" "$OPS"
row 6 "Bind for zed once one of the fifteen has ended: answer" "-" "$(printf '%s' "$ANS" | jq -c '{version,refusal}')"
find Z3 marlowfen '["host_references"]'; row 6 "zed's record until the retire is sent: Find on his binding" "$NREF" "the reference stood for the whole wait"
retire Z3 hr/review-zed 1
find Z3 marlowfen '["host_references"]'; row 6 "zed behind the retire" "$NREF" "expected 0"
gw_stop Z3
QUIET=1; for i in $(seq 1 14); do gw_stop "R$i"; done
