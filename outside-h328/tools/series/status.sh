#!/bin/sh
# The status right behind a removal or a damage, on the head with the status prototype.
export H328_HOME=/data/tsw/tmp/h328.jBzMwY H328_BIN=/data/tsw/tmp/h328.jBzMwY/wl-proto-d
R=/home/tsw/research/outside/h328/tools/run.sh
i=0
for what in remove=dir:search-families remove=family:bootstrap.json remove=dir:eidnara/lifecycle/generations remove=seed:search.sqlite damage=flip damage=swap damage=add remove=family:search.sqlite wait=10; do
  i=$((i+1))
  $R st$i 200 "rebuild=20,q,status,$what,q,status,wait=6000,q,status,rebuild=20,wait=3000,q,status"
done
echo status done
