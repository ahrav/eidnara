#!/bin/sh
# bench5.sh <scratch>: where the clearing's cost is. Four rounds of three arms at two windows, one after another: the tip's fixture, the prototype's, and a probe of the prototype that clears a block only where it is smaller than 64 KiB (no candidate: a larger block keeps its bytes).
S="$1"
cd /data/tsw/checkout || exit 1
for round in 1 2 3 4; do
  for size in 250 4000; do
    if [ "$size" = 250 ]; then w=s; else w=b; fi
    H428_ACTS=bench H428_BENCH_STEPS=120 H428_BIG_TOKENS=$size H428_WINDOW=4000000 outside/h428/rig/run-cell.sh "$S" b1 "c${w}t00$round" L 5 "$S/fixture-tip" "bench5-tip, steps of $size tokens"
    H428_ACTS=bench H428_BENCH_STEPS=120 H428_BIG_TOKENS=$size H428_WINDOW=4000000 outside/h428/rig/run-cell.sh "$S" b2 "c${w}p00$round" L 5 "$S/fixture-proto" "bench5-prototype, steps of $size tokens"
    H428_ACTS=bench H428_BENCH_STEPS=120 H428_BIG_TOKENS=$size H428_WINDOW=4000000 outside/h428/rig/run-cell.sh "$S" b3 "c${w}s00$round" L 5 "$S/fixture-probe-small" "bench5-probe: blocks under 64 KiB cleared, steps of $size tokens"
  done
done
echo done > "$S/bench5.done"
