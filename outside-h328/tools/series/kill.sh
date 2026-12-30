#!/bin/sh
# The daemon's process ended inside a rebuild (abort, no shutdown) at three moments, and started again.
export H328_HOME=/data/tsw/tmp/h328.jBzMwY H328_BIN=/data/tsw/tmp/h328.jBzMwY/wl-tip5
R=/home/tsw/research/outside/h328/tools/run.sh
for ms in 150 900 1600; do
  $R k$ms 1000 "probe=before,abort-in-rebuild=$ms" H328_OUT=killed
  $R k$ms 0 "q,status,probe=reopened,settle=90,q,status,probe=settled,inside=commit,wait=12000,q,status,probe=committed" H328_REOPEN=1 H328_OUT=check
done
echo kill done
