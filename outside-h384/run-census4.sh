#!/bin/sh
# Seat h384: the census four ways. No source is edited while this runs.
S=/data/tsw/tmp/h384.u1ikzx
cd /data/tsw/checkout || exit 1
CENSUS="cargo test --locked -p daemon --test principal_records outside_h384_the_audience -- --nocapture"
$CENSUS > $S/census-tip.log 2>&1; echo "census tip: $?" > $S/census4.progress
EIDNARA_H384_FLOOR=cite $CENSUS > $S/census-cite.log 2>&1; echo "census cite: $?" >> $S/census4.progress
EIDNARA_H384_FLOOR=all $CENSUS > $S/census-all.log 2>&1; echo "census all: $?" >> $S/census4.progress
EIDNARA_H384_FLOOR=born $CENSUS > $S/census-born.log 2>&1; echo "census born: $?" >> $S/census4.progress
touch $S/census4.done
