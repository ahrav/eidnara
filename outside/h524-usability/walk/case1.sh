#!/usr/bin/env bash
# case 1: a grant of one record to one principal, and its taking back by `retire`
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case1"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
WS=ws-c1-run${RUN:-2}; SRC='["memory","host_references"]'; OPS='["find","read","write","end"]'
gw_start A; gw_bind A "$WS" alice s-a "$SRC" "$OPS"
gw_start B; gw_bind B "$WS" bob s-b "$SRC" "$OPS"
refer A docs/plan-7 4 1 '["quillonharbor plan","team north"]'
find A quillonharbor '["host_references"]'; row 1 "alice finds the record granted to her (same gateway)" "$NREF" "expected 1"
find B quillonharbor '["host_references"]'; row 1 "bob, same workspace, no grant: Find" "$NREF" "expected 0"
find A quillonharbor '["memory","host_references"]'; row 1 "alice, Find over memory and host_references" "$NREF" "expected 1"
retire A docs/plan-7 4
find A quillonharbor '["host_references"]'; row 1 "alice behind the retire, same gateway" "$NREF" "expected 0"
gw_start A2; gw_bind A2 "$WS" alice s-a2 "$SRC" "$OPS"
find A2 quillonharbor '["host_references"]'; row 1 "alice behind the retire, new gateway" "$NREF" "expected 0"
gw_stop A; gw_stop B; gw_stop A2
host stop; host start < /dev/null > "$W/restart.txt" 2>&1; cat "$W/restart.txt" | cut -c1-120
gw_start A3; gw_bind A3 "$WS" alice s-a3 "$SRC" "$OPS"
for i in 1 2 3; do find A3 quillonharbor '["host_references"]'; printf '%s' "$ANS" | grep -q unavailable || break; sleep 1; done
row 1 "alice behind the retire and a daemon restart, new gateway" "$NREF" "expected 0"
gw_stop A3
