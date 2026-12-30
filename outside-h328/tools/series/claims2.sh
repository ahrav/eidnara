#!/bin/sh
export H328_HOME=/data/tsw/tmp/h328.jBzMwY H328_BIN=/data/tsw/tmp/h328.jBzMwY/wl-tip7
R=/home/tsw/research/outside/h328/tools/run.sh
$R s3000 0 'load=12000,load-rebuild=commit,load=12000' H328_REOPEN=1 H328_OUT=claims H328_CLAIMS=1
$R s10000 0 'load=15000,load-rebuild=commit,load=15000' H328_REOPEN=1 H328_OUT=claims H328_CLAIMS=1
echo claims2 done
