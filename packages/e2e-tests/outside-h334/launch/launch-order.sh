#!/bin/bash
# The order of the arms, crossed over two lanes: each lane runs both orders one after another on its own eleven cores.
# op = the means in their order (none, keyed, eidnara, eidnara_off), or = reversed.
cd /data/tsw/checkout/packages/e2e-tests || exit 1
( ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" op 1 1 0-10; ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" or 1 1 0-10 --means eidnara_off,eidnara,keyed,none; ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" op 2 1 0-10 ) &
( ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" or 11 1 16-26 --means eidnara_off,eidnara,keyed,none; ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" op 11 1 16-26; ./outside-h334/series2.sh "/data/tsw/tmp/h334.KwXwTv" or 12 1 16-26 --means eidnara_off,eidnara,keyed,none ) &
wait
echo done > "/data/tsw/tmp/h334.KwXwTv/logs/launch-order.done"
