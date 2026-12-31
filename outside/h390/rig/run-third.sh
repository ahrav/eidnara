#!/bin/bash
# Outside seat h390: the rigs on the payload built from the third prototype commit: the roads first, alone, since it
# times a Find; then the must-nots and the queries by words side by side.
/data/tsw/tmp/h390.gnsvB1/run-roads.sh proto-3 > /data/tsw/tmp/h390.gnsvB1/roads-proto-3.log 2>&1
H390_RIG=route-order-must-nots /data/tsw/tmp/h390.gnsvB1/run-roads.sh must-nots-4 > /data/tsw/tmp/h390.gnsvB1/roads-must-nots-4.log 2>&1 &
H390_RIG=keyword-queries /data/tsw/tmp/h390.gnsvB1/run-roads.sh keywords-2 > /data/tsw/tmp/h390.gnsvB1/roads-keywords-2.log 2>&1 &
wait
echo THIRD-DONE > /data/tsw/tmp/h390.gnsvB1/third.done
