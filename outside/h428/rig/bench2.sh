#!/bin/sh
# bench2.sh <scratch>: six rounds of two arms, one after another: the tip's fixture and the prototype's.
S="$1"
cd /data/tsw/checkout || exit 1
for round in 1 2 3 4 5 6; do
  H428_ACTS=bench H428_BENCH_STEPS=120 H428_WINDOW=4000000 outside/h428/rig/run-cell.sh "$S" b1 "bu000$round" L 5 "$S/fixture-tip" "bench2-tip"
  H428_ACTS=bench H428_BENCH_STEPS=120 H428_WINDOW=4000000 outside/h428/rig/run-cell.sh "$S" b2 "bp000$round" L 5 "$S/fixture-proto" "bench2-prototype"
done
echo done > "$S/bench2.done"
