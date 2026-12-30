#!/bin/bash
# The second pair of persons of seat h303 (no look between the ways): install, setup, the ten sessions.
S=/data/tsw/tmp/h303.0aRkP9
p=$1
bash $S/rig/install.sh $p > $S/out/install-$p.log 2>&1
bash $S/rig/setup.sh $p > $S/out/setup-run-$p.log 2>&1
cd $S/rig && /usr/bin/bun talk.ts $p > $S/out/talk-run-$p.log 2>&1
/usr/bin/bun scan.ts $p base > $S/out/scan-run-$p-base.log 2>&1
echo "SECOND-DONE $p $(date -u +%T)" >> $S/out/second-$p.log
