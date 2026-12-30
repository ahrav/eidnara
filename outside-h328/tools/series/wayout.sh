#!/bin/sh
# The operator's way out behind a removal or a damage that no rebuild healed: a disable and an authorized recovery.
export H328_HOME=/data/tsw/tmp/h328.jBzMwY H328_BIN=/data/tsw/tmp/h328.jBzMwY/wl-tip6
R=/home/tsw/research/outside/h328/tools/run.sh
out='disable,status,recover,settle=40,q,status,inside=commit,wait=9000,q,status'
$R w1 200 "rebuild=20,q,remove=dir:search-families,q,status,$out"
$R w2 200 "rebuild=20,q,remove=family:bootstrap.json,q,status,$out"
$R w3 200 "rebuild=20,q,damage=flip,q,rebuild=20,q,status,$out"
$R w4 200 "rebuild=20,q,remove=dir:search-lifecycle,wait=6000,q,status,$out"
$R w5 200 "rebuild=20,q,remove=dir:search-families,remove=dir:eidnara/lifecycle/generations,remove=dir:search-lifecycle,wait=6000,q,status,$out"
$R w6 200 "rebuild=20,q,remove=seed:search.sqlite,q,status,$out"
echo wayout done
