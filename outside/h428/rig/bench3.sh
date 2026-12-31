#!/bin/sh
# bench3.sh <scratch>: six rounds of three arms, one after another: the tip's fixture, the prototype's, and a probe of the prototype in which a reallocation is handed on to mimalloc as it came (it clears frees alone, and is no candidate: a moved block's old bytes stay).
S="$1"
cd /data/tsw/checkout || exit 1
for round in 1 2 3 4 5 6; do
  H428_ACTS=bench H428_BENCH_STEPS=120 H428_WINDOW=4000000 outside/h428/rig/run-cell.sh "$S" b1 "bv000$round" L 5 "$S/fixture-tip" "bench3-tip"
  H428_ACTS=bench H428_BENCH_STEPS=120 H428_WINDOW=4000000 outside/h428/rig/run-cell.sh "$S" b2 "bq000$round" L 5 "$S/fixture-proto" "bench3-prototype"
  H428_ACTS=bench H428_BENCH_STEPS=120 H428_WINDOW=4000000 outside/h428/rig/run-cell.sh "$S" b3 "br000$round" L 5 "$S/fixture-probe-realloc" "bench3-probe: frees cleared, reallocations handed on"
done
echo done > "$S/bench3.done"
