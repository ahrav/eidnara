#!/bin/sh
# Seat h384: every test program of the daemon with both prototypes on (the floor's value born, and the named files),
# on the tree of the branch's fourth commit. No source is edited while this runs.
S=/data/tsw/tmp/h384.u1ikzx
cd /data/tsw/checkout || exit 1
export CARGO_INCREMENTAL=0
git rev-parse HEAD > $S/full2.progress; git status --short >> $S/full2.progress; date -u >> $S/full2.progress
EIDNARA_H384_FLOOR=born EIDNARA_H384_NAMED=1 cargo nextest run --locked -p daemon --no-fail-fast > $S/full2-both.log 2>&1; echo "full both: $?" >> $S/full2.progress
date -u >> $S/full2.progress
touch $S/full2.done
