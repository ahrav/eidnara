#!/bin/bash
# A lane's home: the configuration that the documented setup wrote into the base home ($2, default h), copied.
# Pi's settings name the package by a path relative to ~/.pi/agent, so the copy stands beside the base.
S=/data/tsw/tmp/h288.RugW
lane=$1; base=${2:-h}
rm -rf "$S/hl-$lane"; mkdir -p "$S/hl-$lane"
cp -a "$S/$base/.config" "$S/$base/.pi" "$S/hl-$lane/"
echo "$S/hl-$lane"
