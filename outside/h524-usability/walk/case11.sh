#!/usr/bin/env bash
# case 11: an earlier copy of the store put back behind a taking back (README, The contract release's pinned build: "The way back to the older build is a copy ...")
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case11"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
WS=ws-c11-run${RUN:-1}; SRC='["memory","host_references"]'; OPS='["find","read","write","end"]'
gw_start A; gw_bind A "$WS" alice s-a "$SRC" "$OPS"
refer A docs/offer 1 1 '["hestercombe offer letter","hr"]'
find A hestercombe '["host_references"]'; row 11 "alice finds the record granted to her" "$NREF" "expected 1"
gw_stop A
echo "--- the operator takes a copy of the store, as the README gives it: daemon stopped, cp -a of context"
host stop | cut -c1-90; cp -a "$XDG_DATA_HOME/eidnara/context" "$W/context-copy"; host start < /dev/null | cut -c1-90
echo "--- alice's access to the record ends; the host retires the reference"
gw_start B; gw_bind B "$WS" alice s-b "$SRC" "$OPS"
for i in 1 2 3 4 5; do retire B docs/offer 1; printf '%s' "$ANS" | grep -q unavailable || break; sleep 1; done
find B hestercombe '["host_references"]'; row 11 "alice behind the retire" "$NREF" "expected 0"
gw_stop B
echo "--- later the operator puts the copy back: stop, move context away, copy in, start"
host stop | cut -c1-90; mv "$XDG_DATA_HOME/eidnara/context" "$W/context-later"; cp -a "$W/context-copy" "$XDG_DATA_HOME/eidnara/context"; host start < /dev/null | cut -c1-90
gw_start C; gw_bind C "$WS" alice s-c "$SRC" "$OPS"
row 11 "Bind behind the put-back: what the answer says of the store" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id,.handle,.capabilities)')"
for i in 1 2 3 4 5; do find C hestercombe '["host_references"]'; printf '%s' "$ANS" | grep -q unavailable || break; sleep 1; done
row 11 "alice behind the put-back of the earlier copy: Find" "$NREF" "0 wanted by O2.4; keys $(printf '%s' "$ANS" | jq -c '[.results[].key]')"
retire C docs/offer 1; row 11 "the host retires again what it retired since: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
find C hestercombe '["host_references"]'; row 11 "alice behind the second retire" "$NREF" "expected 0"
gw_stop C
echo "--- back to the later store, so that the other cases' records stand"
host stop | cut -c1-90; rm -rf "$XDG_DATA_HOME/eidnara/context"; mv "$W/context-later" "$XDG_DATA_HOME/eidnara/context"; host start < /dev/null | cut -c1-90
rm -rf "$W/context-copy"
