#!/bin/sh
# Outside seat h529: one cost run to a log of its own under the scratch directory, with copies of the test program and
# of the two builds of eidnara-host, so that a later build of the tree changes no run.
# usage: costs.sh <scratch> <label> <sizes> <tip|proto>
S="$1"; LABEL="$2"; SIZES="$3"; ARM="$4"
cd /data/tsw/checkout || exit 1
export H529_SIZES="$SIZES"
if [ "$ARM" = tip ]; then
  export H529_BIN="$HOME/research/outside/tip-bin/eidnara-host-e2a98aa3ad-debug-assertions"
  export H529_NO_LEVEL=1
else
  export H529_BIN="$HOME/research/outside/proto-bin/eidnara-host-991cb3e4c0-debug-assertions"
fi
LOG="$S/costs-$ARM-$LABEL.log"
timeout 3000 "$HOME/research/outside/proto-bin/portable_build-h529" h529_costs --ignored --nocapture --test-threads=1 > "$LOG" 2>&1
echo "exit $?" >> "$LOG"
date -u +%H:%M:%S >> "$LOG"
