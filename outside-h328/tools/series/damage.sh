#!/bin/sh
# The seed and the family damaged under the running daemon, on the tip and on the prototype.
export H328_HOME=/data/tsw/tmp/h328.jBzMwY
for variant in tip5 proto3; do
  export H328_BIN=$H328_HOME/wl-$variant
  for how in damage=flip damage=swap damage=add remove=seed:search.sqlite remove=seed:manifest.json remove=seed:seed-report.json damage=family-flip; do
    name=dmg-$variant-$(echo $how | tr '=:.' '---')
    /home/tsw/research/outside/h328/tools/run.sh $name 50 "rebuild=20,q,$how,q,wait=6000,q,status,rebuild=20,wait=3000,q,status,restart,q,inside=commit,wait=9000,q,status"
  done
done
echo damage done
