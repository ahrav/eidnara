#!/bin/bash
# Series B: ten runs under a processor load of 96 spinning shells, three at a time.
cd /data/tsw/checkout/packages/e2e-tests || exit 1
./outside-h334/load.sh start "/data/tsw/tmp/h334.KwXwTv/load.pids" 96
sleep 5
uptime > "/data/tsw/tmp/h334.KwXwTv/logs/series-b.uptime-start"
BODIES=1 ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" b 1 4 - &
BODIES=1 ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" b 11 3 - &
BODIES=1 ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" b 21 3 - &
wait
uptime > "/data/tsw/tmp/h334.KwXwTv/logs/series-b.uptime-end"
./outside-h334/load.sh stop "/data/tsw/tmp/h334.KwXwTv/load.pids"
echo done > "/data/tsw/tmp/h334.KwXwTv/logs/launch-b.done"
