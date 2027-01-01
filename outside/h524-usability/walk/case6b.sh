#!/usr/bin/env bash
# case 6b: sixteen gateways bound; the seventeenth, for a retire of a principal with no live gateway
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case6b"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
WS=ws-c6-run${RUN:-1}; SRC='["memory","host_references"]'; OPS='["find","read","write","end"]'
QUIET=1
for i in $(seq 1 16); do gw_start "R$i"; gw_bind "R$i" "$WS" "reader-$i" "s-r$i" "$SRC" "$OPS"; done
printf 'sixteenth: %s\n' "$(printf '%s' "$ANS" | jq -c '{version,refusal}')"
unset QUIET
t0=$(date +%s%N); gw_start Z2; gw_bind Z2 "$WS" zed s-z2 "$SRC" "$OPS"; t1=$(date +%s%N)
row 6 "Bind of a gateway for zed's retire while sixteen gateways are bound: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id,.handle,.capabilities)') after $(( (t1 - t0) / 1000000 )) ms"
retire Z2 hr/review-zed 1; row 6 "a retire written to that gateway: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
gw_stop Z2
QUIET=1; for i in $(seq 1 16); do gw_stop "R$i"; done
cat "$W/Z2.err"
