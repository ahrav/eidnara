#!/bin/bash
# Seat h250: one condition's walk in short. usage: sum.sh <name>...
S=$(cat /home/tsw/research/outside/scratch-path.txt)
for n in "$@"; do C=$S/c/$n
  echo "=== $n: $(tr '\n' ' ' < $C/log/walk.out 2>/dev/null)"
  awk -F'\t' '{printf "%s:%s(%ss) ", $1, $2, $3} END {print ""}' $C/log/steps.tsv
  for f in $C/sessions/*.txt; do [ -f "$f" ] || continue; b=${f##*/}
    echo "  -- $b: mem=[$(grep -h -m1 -o 'Memories: [0-9]*' $f)] blockRule=$(grep -c 'conversation.*blockHasRule=true' $f) noBlock=$(grep -c 'conversation.*block=no' $f) capture=$(grep -c 'MODEL.*memory_capture' $f) notOpened=$(grep -c 'DID NOT OPEN' $f) noAnswer=$(grep -c 'NO ANSWER' $f)"
    grep -h -E 'TOLD: \[notify\]|DID NOT OPEN|NO ANSWER|refused-host' $f | grep -v '## Eidnara Status' | sort | uniq -c | cut -c1-330 | head -8
  done
done
