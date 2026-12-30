#!/bin/bash
# Series E3, on the fixture built with the prototype of the block's order (crates/daemon/src/memory_render.rs):
# p = ten runs with the reader that weighs position (reader-run.ts), the means keyed and eidnara, as series e;
# q = two runs of the unchanged runner with all four means.
cd /data/tsw/checkout/packages/e2e-tests || exit 1
RUNNER=reader-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" p 1 2 40-50 --means keyed,eidnara &
RUNNER=reader-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" p 11 2 51-61 --means keyed,eidnara &
RUNNER=reader-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" p 21 2 62-72 --means keyed,eidnara &
RUNNER=reader-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" p 31 2 73-83 --means keyed,eidnara &
RUNNER=reader-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" p 41 2 84-94 --means keyed,eidnara &
./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" q 1 1 0-10 &
./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" q 11 1 16-26 &
wait
echo done > "/data/tsw/tmp/h334.KwXwTv/logs/launch-e3.done"
