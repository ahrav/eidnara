#!/bin/sh
# Outside seat h568: the runs that are taken with nothing else of the seat at work, one after the other.
# usage: quiet-runs.sh <scratch> <label>
S="${1:?}"; L="${2:?}"
TIP="$HOME/research/outside/tip-bin/eidnara-host-6925c2742b-debug-assertions"
PROTO="$HOME/research/outside/proto-bin/eidnara-host-proto2-debug-assertions"
T="$HOME/research/outside/h568-bin/portable_build-h"
run() { # <log> <bin> <sizes> <test>
  H568_BIN="$2" H568_SIZES="$3" "$T" "$4" --ignored --nocapture --test-threads=1 > "$S/$1" 2>&1
  echo "exit $?" >> "$S/$1"; date -u +%H:%M:%S >> "$S/$1"
}
date -u +%H:%M:%S > "$S/quiet-$L.started"
run "equal-tip-1000-$L.log" "$TIP" 1000 h568_equal_pass
run "equal-proto2-1000-$L.log" "$PROTO" 1000 h568_equal_pass
run "equal-tip-10000-$L.log" "$TIP" 10000 h568_equal_pass
run "equal-proto2-10000-$L.log" "$PROTO" 10000 h568_equal_pass
run "pass-cost-proto2-1000-$L.log" "$PROTO" 1000 h568_pass_cost
run "pass-cost-proto2-10000-$L.log" "$PROTO" 10000 h568_pass_cost
"$HOME/research/outside/scripts/measure-cells.sh" "$S" "measure-final-$L.log" roots 0 fresh rootsc 1000 fresh,changed:1 roots 1000 changed:10,changed:30,deleted:10 roots 10000 fresh rootsb 10000 fresh roots 10000 changed:1,changed:3,deleted:1,deleted:3 roots 100000 fresh
run "disposal-tip-1000-$L.log" "$TIP" 1000 h568_disposal
H568_HISTORIES=fresh,changed:1 run "copies-proto2-1000-$L.log" "$PROTO" 1000 h568_copies
H568_HISTORIES=fresh,changed:1 run "copies-tip-1000-$L.log" "$TIP" 1000 h568_copies
date -u +%H:%M:%S > "$S/quiet-$L.done"
