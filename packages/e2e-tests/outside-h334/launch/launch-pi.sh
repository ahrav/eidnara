#!/bin/bash
# The same world with the harness Pi (pi-run.ts), on the tip's fixture: ya = ten runs one after another, alone on the
# host; then yc = ten runs held to two cores, five at a time; then yb = six runs under 96 spinning shells, three at a time.
cd /data/tsw/checkout/packages/e2e-tests || exit 1
BODIES=1 RUNNER=pi-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" ya 1 10 -
echo done > "/data/tsw/tmp/h334.KwXwTv/logs/launch-pi-a.done"
BODIES=1 RUNNER=pi-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" yc 1 2 0,1 &
BODIES=1 RUNNER=pi-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" yc 11 2 8,9 &
BODIES=1 RUNNER=pi-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" yc 21 2 16,17 &
BODIES=1 RUNNER=pi-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" yc 31 2 24,25 &
BODIES=1 RUNNER=pi-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" yc 41 2 32,33 &
wait
echo done > "/data/tsw/tmp/h334.KwXwTv/logs/launch-pi-c.done"
./outside-h334/load.sh start "/data/tsw/tmp/h334.KwXwTv/load.pids" 96
sleep 5
BODIES=1 RUNNER=pi-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" yb 1 2 - &
BODIES=1 RUNNER=pi-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" yb 11 2 - &
BODIES=1 RUNNER=pi-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" yb 21 2 - &
wait
./outside-h334/load.sh stop "/data/tsw/tmp/h334.KwXwTv/load.pids"
echo done > "/data/tsw/tmp/h334.KwXwTv/logs/launch-pi.done"
