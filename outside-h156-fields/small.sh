#!/bin/bash
# A second, fresh data root for the two small sizes: the daemon's start to its first answer and to its first block
# at about 100 and about 1,000 memories (the first run of the campaign did not time the first block).
# Usage: small.sh <out.jsonl>
out=$1
H=/home/tsw/research/outside/h156
export H156_ENV=/home/tsw/research/outside/env-e-install.sh
. $H156_ENV
mkdir -p "$XDG_DATA_HOME" && chmod 700 "$XDG_DATA_HOME"
cd "$S/proj" && eidnara daemon start --json > /dev/null 2>&1
cd /data/tsw/checkout/packages/e2e-tests
from=0
for size in 100 1000; do
  bun $H/fill.ts $from $size $H/fill-small.jsonl || exit 1
  from=$size
  $H/startup.sh "small-$size" "$out" 10
done
cd "$S/proj" && eidnara daemon stop --json > /dev/null 2>&1
echo done
