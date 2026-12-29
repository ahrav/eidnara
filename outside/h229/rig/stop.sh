#!/bin/bash
# Stops the daemon of one cell root: bash stop.sh <root name>...
S=/data/tsw/tmp/h229.nEBdg8
source $S/rig/person-env.sh
for name in "$@"; do
  XDG_DATA_HOME=$S/d/$name XDG_CONFIG_HOME=$S/c/$name eidnara daemon stop 2>&1 | sed 's/\x1b\[[0-9;?]*[A-Za-z]//g' | grep -v '^\s*$' | head -3
done
