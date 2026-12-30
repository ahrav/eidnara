#!/bin/sh
# The sizes one after the other, so that no two timed cases share the host with each other.
export H328_HOME=/data/tsw/tmp/h328.jBzMwY H328_BIN=/data/tsw/tmp/h328.jBzMwY/wl-tip
for fill in 3000 10000 30000; do
  /home/tsw/research/outside/h328/tools/run.sh s$fill $fill 'probe=before,load=3000,load-rebuild,load=4000,load-rebuild,restart,load-commit=600000,load=4000,probe=after'
  date -u
done
echo chain1 done
