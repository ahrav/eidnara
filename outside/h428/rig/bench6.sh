#!/bin/sh
# bench6.sh <scratch>: the prototype with large blocks given back to the kernel, against the prototype that writes over every block, and the tip. Six rounds of three arms at two windows, one after another.
S="$1"
cd /data/tsw/checkout || exit 1
for round in 1 2 3 4 5 6; do
  for size in 250 4000; do
    if [ "$size" = 250 ]; then w=s; else w=b; fi
    H428_ACTS=bench H428_BENCH_STEPS=120 H428_BIG_TOKENS=$size H428_WINDOW=4000000 outside/h428/rig/run-cell.sh "$S" b1 "d${w}t00$round" L 5 "$S/fixture-tip" "bench6-tip, steps of $size tokens"
    H428_ACTS=bench H428_BENCH_STEPS=120 H428_BIG_TOKENS=$size H428_WINDOW=4000000 outside/h428/rig/run-cell.sh "$S" b2 "d${w}p00$round" L 5 "$S/fixture-proto" "bench6-prototype that writes over every block, steps of $size tokens"
    H428_ACTS=bench H428_BENCH_STEPS=120 H428_BIG_TOKENS=$size H428_WINDOW=4000000 outside/h428/rig/run-cell.sh "$S" b3 "d${w}q00$round" L 5 "$S/fixture-proto2" "bench6-prototype that gives large blocks back, steps of $size tokens"
  done
done
echo done > "$S/bench6.done"
