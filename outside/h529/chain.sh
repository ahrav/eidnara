#!/bin/sh
# Outside seat h529: the final runs on the branch's binary of 991cb3e4c0 and on the tip's, one after the other, each to
# a record of its own. Copies of the test program and of the two builds are run, so that no later build changes a run.
S="$1"
R="$HOME/research/outside/records"
T="$HOME/research/outside/proto-bin/portable_build-h529"
PROTO="$HOME/research/outside/proto-bin/eidnara-host-991cb3e4c0-debug-assertions"
cd /data/tsw/checkout || exit 1
one() {
  log="$1"; shift
  ( "$@" > "$log" 2>&1; echo "exit $?" >> "$log"; date -u +%H:%M:%S >> "$log" )
}
one "$R/cases-prototype-991cb3e4c0.log" env H529_BIN="$PROTO" "$T" h529_cases --ignored --nocapture --test-threads=1
one "$R/two-writers-991cb3e4c0.log" env H529_BIN="$PROTO" "$T" h529_the_kept --ignored --nocapture --test-threads=1
"$S/costs.sh" "$S" 1000-e 1000 proto
"$S/costs.sh" "$S" 1000-f 1000 proto
"$S/costs.sh" "$S" 10000-c 10000 proto
"$S/costs.sh" "$S" 100000-a 100000 tip
"$S/costs.sh" "$S" 100000-b 100000 proto
echo "done $(date -u +%H:%M:%S)" > "$S/chain-done"
