#!/bin/bash
# Series E2: ten runs with nothing changed but the scripted reader, which weighs position (reader-run.ts); the means
# keyed and eidnara, five runs at a time, each lane on eleven cores of its own.
cd /data/tsw/checkout/packages/e2e-tests || exit 1
RUNNER=reader-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" e 1 2 40-50 --means keyed,eidnara &
RUNNER=reader-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" e 11 2 51-61 --means keyed,eidnara &
RUNNER=reader-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" e 21 2 62-72 --means keyed,eidnara &
RUNNER=reader-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" e 31 2 73-83 --means keyed,eidnara &
RUNNER=reader-run.ts ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" e 41 2 84-94 --means keyed,eidnara &
wait
echo done > "/data/tsw/tmp/h334.KwXwTv/logs/launch-e2.done"
