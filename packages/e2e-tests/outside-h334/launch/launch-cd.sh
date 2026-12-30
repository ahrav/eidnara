#!/bin/bash
# Series C: ten runs, each held to two cores (five at a time, each on two cores of its own).
# Series D: runs with one thing changed, each lane on eleven cores of its own: d = nothing changed (the control),
# r = the means in the reverse order, long-path-pad-xx- = an output directory of 47 bytes, s = one of 24 bytes (root /data/tsw/tmp/hegE),
# v02 = nothing changed, with each request's body kept.
cd /data/tsw/checkout/packages/e2e-tests || exit 1
BODIES=1 ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" c 1 2 0,1 &
BODIES=1 ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" c 11 2 8,9 &
BODIES=1 ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" c 21 2 16,17 &
BODIES=1 ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" c 31 2 24,25 &
BODIES=1 ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" c 41 2 32,33 &
BODIES=1 ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" d 1 3 40-50 &
BODIES=1 ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" r 1 3 51-61 --means eidnara_off,eidnara,keyed,none &
BODIES=1 ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" long-path-pad-xx- 1 3 62-72 &
BODIES=1 ./outside-h334/series2.sh "/data/tsw/tmp/hegE" s 1 3 73-83 &
BODIES=1 ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" v 2 1 84-94 &
wait
echo done > "/data/tsw/tmp/h334.KwXwTv/logs/launch-cd.done"
