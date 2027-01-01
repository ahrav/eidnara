#!/bin/sh
# Outside seat h568: the runs of the prototype whose end of a pass goes in parts (the third build of it), one after
# the other, and the equal pass at 100,000 on the tip's build and on the prototype's.
# usage: parts-runs.sh <scratch> <label>
S="${1:?}"; L="${2:?}"
TIP="$HOME/research/outside/tip-bin/eidnara-host-6925c2742b-debug-assertions"
PROTO="$HOME/research/outside/proto-bin/eidnara-host-proto3-debug-assertions"
T="$HOME/research/outside/h568-bin/portable_build-n"
run() { # <log> <bin> <sizes> <test>
  H568_BIN="$2" H568_SIZES="$3" "$T" "$4" --ignored --nocapture --test-threads=1 > "$S/$1" 2>&1
  echo "exit $?" >> "$S/$1"; date -u +%H:%M:%S >> "$S/$1"
}
run "cases-proto3-$L.log" "$PROTO" 0 h568_cases
run "guards-proto3-$L.log" "$PROTO" 0 h568_guards
run "pass-cost-proto3-1000-$L.log" "$PROTO" 1000 h568_pass_cost
run "pass-cost-proto3-10000-$L.log" "$PROTO" 10000 h568_pass_cost
H568_ROOTS="$S/roots" run "pass-limit-proto3-$L.log" "$PROTO" 10000,100000 h568_pass_limit
H568_ROOTS="$S/roots" run "equal-proto3-100000-$L.log" "$PROTO" 100000 h568_equal_pass
H568_ROOTS="$S/roots" run "equal-tip-100000-$L.log" "$TIP" 100000 h568_equal_pass
H568_WAY=pass run "restart-proto3-pass-10000-$L.log" "$PROTO" 10000 h568_restart
date -u +%H:%M:%S > "$S/parts-$L.done"
