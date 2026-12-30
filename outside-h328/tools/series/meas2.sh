#!/bin/sh
export H328_HOME=/data/tsw/tmp/h328.jBzMwY
R=/home/tsw/research/outside/h328/tools/run.sh
H328_BIN=$H328_HOME/wl-tip5 $R s30000 0 'load=6000x1,load=6000x1,load=6000x4,load=6000x4' H328_REOPEN=1 H328_OUT=single
H328_BIN=$H328_HOME/wl-proto3 $R s30000 0 'load=6000x1,load=6000x1,load=6000x4,load=6000x4' H328_REOPEN=1 H328_OUT=single-proto
H328_BIN=$H328_HOME/wl-proto-b2 $R s3000 0 'load-rebuild,load-rebuild' H328_REOPEN=1 H328_OUT=win-protob2
H328_BIN=$H328_HOME/wl-tip5 $R s10000 0 'load-rebuild' H328_REOPEN=1 H328_OUT=win-tip
H328_BIN=$H328_HOME/wl-proto-b2 $R s10000 0 'load-rebuild,load-rebuild' H328_REOPEN=1 H328_OUT=win-protob2
H328_BIN=$H328_HOME/wl-proto-b2 $R s30000 0 'load-rebuild' H328_REOPEN=1 H328_OUT=win-protob2
echo meas2 done
