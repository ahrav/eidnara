#!/usr/bin/env bash
# run-all.sh: every case file against one gateway each, on the build that env.sh names
S=/data/tsw/tmp/h360.eVDwVg
for g in a b c d e f1 f2 g h m; do
  echo "== group $g"
  timeout 120 $S/bin/gw.sh $S/out/$g "$(cat $S/cases/bind-$g.txt)" $S/cases/$g.txt > $S/out/$g.print 2>&1
  tail -1 $S/out/$g.print
done
