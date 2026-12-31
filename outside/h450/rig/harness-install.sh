#!/bin/bash
# The harness under a prefix of its own, as a person would have it: OpenCode 1.19.6 from the npm registry.
S=/data/tsw/tmp/h450.uJaZqH
export HOME=$S/nh
export PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
export TMPDIR=$S/t
mkdir -p $S/nh $S/t $S/g
inst() { name=$1; shift; npm_config_prefix=$S/g/$name npm install -g "$@" 2>&1 | tail -2; ls $S/g/$name/bin; }
inst o196 opencode-ai@1.19.6
echo HARNESS-DONE
