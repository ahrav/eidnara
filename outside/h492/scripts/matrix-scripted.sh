#!/bin/sh
# matrix-scripted.sh <keeps: 0|1|2>: every plant of h492-filter.ts on the suite's scripted provider, version 2's files.
D=/data/tsw/tmp/h492.ZLDs6F
k=$1
for p in none find-cache read-cache end-unsent-alias end-unsent-binding stale-on-denied-find stale-on-denied-read shared-read-cache shared-find-cache read-cache-behind-binding-end find-cache-behind-binding-end read-cache-behind-alias-end find-cache-behind-alias-end side-store; do
  $D/run.sh s-k$k-$p scripted 2 $p $k > $D/runs/s-k$k-$p.summary 2>&1
done
echo done > $D/runs/matrix-scripted-k$k.done
