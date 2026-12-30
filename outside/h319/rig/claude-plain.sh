#!/bin/bash
# Seat h319: the repository's own script for the third row, unchanged, run n times: bash claude-plain.sh <n>
S=/data/tsw/tmp/h319.lLnvYC
cd $S/rel || exit 9
for i in $(seq 1 $1); do
  env -i PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin HOME=$S/h TMPDIR=$S/t LANG=C.UTF-8 /usr/bin/bun packages/e2e-tests/scripts/run-tool-only-harness.ts > $S/logs/claude-plain-$i.log 2>&1
  echo "run $i exit $? $(date -u +%T)" >> $S/logs/claude-plain.txt
done
echo PLAIN-DONE >> $S/logs/claude-plain.txt
