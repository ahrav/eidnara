#!/bin/bash
# Seat h410: each harness release under a prefix of its own, as a person would have exactly one of them.
S=/data/tsw/tmp/h410.rwXr
export HOME=$S/nh
export PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
export TMPDIR=$S/t
mkdir -p $S/nh $S/t $S/g
inst() { name=$1; shift; npm_config_prefix=$S/g/$name npm install -g "$@" 2>&1 | tail -2; ls $S/g/$name/bin; }
inst p12 @earendil-works/pi-coding-agent@1.12.0 &
inst p91 @earendil-works/pi-coding-agent@1.9.1 &
inst p80 @earendil-works/pi-coding-agent@1.8.0 &
inst o196 opencode-ai@1.19.6 &
inst o195 opencode-ai@1.19.5 &
wait
echo HARNESS-DONE
