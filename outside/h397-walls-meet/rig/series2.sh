#!/bin/bash
# The second series of the outside seat h397: 32 and 64 daemons started in one instant, and the pinned build of
# release 1 on a root each.
export RIG_SCRATCH=/data/tsw/tmp/h397.pwuEH0
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside/rig
bun atonce.ts tip 32 d-tip-atonce-32 2>&1 | tail -2
bun atonce.ts tip 64 d-tip-atonce-64 2>&1 | tail -2
for n in 1 8; do
  bun run.ts cell pin roots $n 100 e-pin-roots-$n 300 2>&1 | tail -3
  bun run.ts cell pinthp0 roots $n 100 f-pinthp0-roots-$n 300 2>&1 | tail -3
done
bun run.ts cell pin one 8 100 g-pin-one-8 300 2>&1 | tail -3
echo SERIES2-DONE
