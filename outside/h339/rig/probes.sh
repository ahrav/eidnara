#!/bin/bash
# Seat h339: the four small probes once more, each with its output kept under out/.
S=/data/tsw/tmp/h339.XSr9SL
cd $S/rig || exit 9
H339_PORT0=20100 /usr/bin/bun probe110.ts f1 3 2>&1 | grep -v '^\[' > $S/out/probe110.log
H339_PORT0=20200 /usr/bin/bun probe36.ts f2 2>&1 | grep -v '^\[' > $S/out/probe36.log
H339_PORT0=20300 /usr/bin/bun probe-status.ts f3 2>&1 | grep -v '^\[' > $S/out/probe-status.log
H339_PORT0=20400 /usr/bin/bun probe25.ts s3 2>&1 | grep -v '^\[' > $S/out/probe25.log
touch $S/logs/probes.done
