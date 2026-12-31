#!/bin/bash
# The first series of the outside seat h397: a data root for each organization against one root, on the tip's
# release build, with huge pages allowed and turned off. One cell at a time.
export RIG_SCRATCH=/data/tsw/tmp/h397.pwuEH0
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside/rig
for n in 1 2 4 8 16 32; do
  bun run.ts cell tip roots $n 100 a-tip-roots-$n 300 2>&1 | tail -3
  bun run.ts cell tipthp0 roots $n 100 b-tipthp0-roots-$n 300 2>&1 | tail -3
  bun run.ts cell tip one $n 100 c-tip-one-$n 300 2>&1 | tail -3
done
echo SERIES1-DONE
