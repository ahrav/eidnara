#!/bin/bash
# Seat h425: each tool-only harness under a prefix of its own (after seat h410's harness-install.sh).
S=/data/tsw/tmp/h425.NqDb
export HOME=$S/nh
export PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
export TMPDIR=$S/t
mkdir -p $S/nh $S/t $S/g
inst() { name=$1; shift; npm_config_prefix=$S/g/$name npm install -g "$@" 2>&1 | tail -2; ls $S/g/$name/bin; }
inst codex @openai/codex@0.180.0 &
inst gemini @google/gemini-cli@0.74.1 &
wait
echo HARNESS-DONE
