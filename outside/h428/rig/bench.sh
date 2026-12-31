#!/bin/sh
# bench.sh <scratch>: six rounds of three arms, one after another: the tip's fixture, the prototype's fixture with the clearing off, and with it on.
S="$1"
cd /data/tsw/checkout || exit 1
for round in 1 2 3 4 5 6; do
  H428_ACTS=bench H428_BENCH_STEPS=120 H428_WINDOW=4000000 outside/h428/rig/run-cell.sh "$S" b1 "bt000$round" L 5 "$S/fixture-tip" "bench-tip"
  H428_ACTS=bench H428_BENCH_STEPS=120 H428_WINDOW=4000000 outside/h428/rig/run-cell.sh "$S" b2 "bo000$round" L 5 "$S/fixture-clear" "bench-clear-off"
  H428_ACTS=bench H428_BENCH_STEPS=120 H428_WINDOW=4000000 H428_DAEMON_ENV=H428_CLEAR_FREED=1 outside/h428/rig/run-cell.sh "$S" b3 "bc000$round" L 5 "$S/fixture-clear" "bench-clear-on"
done
echo done > "$S/bench.done"
