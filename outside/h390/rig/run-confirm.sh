#!/bin/bash
# Outside seat h390: the two rigs again on the payload built from the branch's second prototype commit.
/data/tsw/tmp/h390.gnsvB1/run-roads.sh proto-2 > /data/tsw/tmp/h390.gnsvB1/roads-proto-2.log 2>&1
H390_RIG=route-order-must-nots /data/tsw/tmp/h390.gnsvB1/run-roads.sh must-nots-2 > /data/tsw/tmp/h390.gnsvB1/roads-must-nots-2.log 2>&1
echo CONFIRM-DONE > /data/tsw/tmp/h390.gnsvB1/confirm.done
