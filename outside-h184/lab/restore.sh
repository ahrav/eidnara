#!/bin/bash
# restore.sh: puts the stopped copy of the release-1 data root back at the path where release 1 wrote it
S=$(cat /home/tsw/h184-scratch-path)
B=${H184_BASE:-base2}; [ -d "$S/$B/d" ] || { echo "no copy $B"; exit 1; }
T=${H184_TARGET:-r1}; rm -rf "$S/$T/d" && mkdir -p "$S/$T" && cp -a "$S/$B/d" "$S/$T/d" && echo "restored $(du -sb "$S/$T/d" | cut -f1) bytes to $T"
