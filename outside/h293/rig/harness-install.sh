#!/bin/bash
# Seat h293: Pi 1.12.0 and OpenCode 1.19.6 under the person's own prefix, as the README names them.
S=/data/tsw/tmp/h293.fyB2Cg
export HOME=$S/h
export PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
export npm_config_prefix=$S/h/g
export TMPDIR=$S/t
mkdir -p $S/h $S/t
npm install -g @earendil-works/pi-coding-agent@1.12.0 opencode-ai@1.19.6 2>&1 | tail -5
ls $S/h/g/bin
echo HARNESS-DONE
