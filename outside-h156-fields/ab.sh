#!/bin/bash
# The same sessions against the same copy of the 10,000-memory data root under two builds: the default branch's tip
# (twice, for the spread of this host) and the prototype. Each build: ten sessions of ten turns for Pi and for OpenCode.
# Usage: ab.sh <out.jsonl>
out=$1
H=/home/tsw/research/outside/h156
for run in base-1:install base-2:install proto-1:install-proto proto-2:install-proto; do
  label=${run%%:*}; inst=${run##*:}
  . /home/tsw/research/outside/env-d10k-$inst.sh
  cd "$S/proj" && eidnara daemon stop --json > /dev/null 2>&1
  eidnara daemon start --json > /dev/null 2>&1
  cd /data/tsw/checkout/packages/e2e-tests
  bun $H/first.ts pi $(date +%s%3N) > /dev/null
  for i in 1 2 3 4 5 6 7 8 9 10; do
    for harness in pi opencode; do
      bun $H/turns.ts $harness 10 quiet | sed "s/^{/{\"label\":\"$label\",\"run\":$i,/" >> "$out"
    done
  done
  cd "$S/proj" && eidnara daemon stop --json > /dev/null 2>&1
done
echo done
