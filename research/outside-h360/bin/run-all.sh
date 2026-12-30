#!/usr/bin/env bash
# run-all.sh: every case file against one gateway each, on the build that env.sh names; OUT names where the answers go
S=/data/tsw/tmp/h360.eVDwVg; OUT=${OUT:-$S/out}
for g in a b c d e f1 f2 g h i j1 j2 k m n o; do
  echo "== group $g"
  timeout 120 $S/bin/gw.sh $OUT/$g "$(cat $S/cases/bind-$g.txt)" $S/cases/$g.txt > $OUT/$g.print 2>&1
  tail -1 $OUT/$g.print
done
