#!/bin/bash
# Series E1: how much of the daemon's processor_ms is its answers to the driver's own asks. The driver's waitFor asks
# every 250 ms; here an environment variable sets that interval (a change of this series alone, in no commit):
# k = 250 ms (the tip's), f = 50 ms, w = 1000 ms. The means eidnara and eidnara_off, two runs each, each lane on
# eleven cores of its own, on the prototype's fixture.
cd /data/tsw/checkout/packages/e2e-tests || exit 1
H334_POLL_MS=250 ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" k 1 1 0-10 --means eidnara,eidnara_off &
H334_POLL_MS=250 ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" k 11 1 16-26 --means eidnara,eidnara_off &
H334_POLL_MS=50 ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" f 1 1 32-42 --means eidnara,eidnara_off &
H334_POLL_MS=50 ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" f 11 1 48-58 --means eidnara,eidnara_off &
H334_POLL_MS=1000 ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" w 1 1 64-74 --means eidnara,eidnara_off &
H334_POLL_MS=1000 ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" w 11 1 80-90 --means eidnara,eidnara_off &
wait
echo done > "/data/tsw/tmp/h334.KwXwTv/logs/launch-e1.done"
