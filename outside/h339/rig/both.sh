#!/bin/bash
# Seat h339: the two playings of record, one behind the other: every row one after the other on one data root (s3),
# then every case's people at work at the same time on a second set of data roots (c2).
S=/data/tsw/tmp/h339.XSr9SL
cd $S/rig || exit 9
H339_PORT0=19400 /usr/bin/bun run.ts s3 g1 p1 a1 s1 c2 full c3 c4 c5 c6 > $S/logs/run-s3.log 2>&1
H339_PORT0=19600 /usr/bin/bun run.ts c2 g1 p1 a1 s1 c2 full c3 c4 c5 c6 > $S/logs/run-c2.log 2>&1
touch $S/logs/both.done
