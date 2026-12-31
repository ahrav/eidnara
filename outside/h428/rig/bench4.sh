#!/bin/sh
# bench4.sh <scratch>: the cost's workload with a small window: 120 steps of some 1,000 characters each; six rounds of two arms, one after another.
S="$1"
cd /data/tsw/checkout || exit 1
for round in 1 2 3 4 5 6; do
  H428_ACTS=bench H428_BENCH_STEPS=120 H428_BIG_TOKENS=250 H428_WINDOW=4000000 outside/h428/rig/run-cell.sh "$S" b1 "bw000$round" L 5 "$S/fixture-tip" "bench4-tip, steps of 1,000 characters"
  H428_ACTS=bench H428_BENCH_STEPS=120 H428_BIG_TOKENS=250 H428_WINDOW=4000000 outside/h428/rig/run-cell.sh "$S" b2 "bx000$round" L 5 "$S/fixture-proto" "bench4-prototype, steps of 1,000 characters"
done
echo done > "$S/bench4.done"
