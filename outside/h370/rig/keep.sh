#!/bin/bash
# keep.sh: the small records of the seat to ~/research/outside (seat h370).
S=/data/tsw/tmp/h370.YO45xI
mkdir -p ~/research/outside/out ~/research/outside/rig ~/research/outside/files
cp -p $S/out/*.log $S/out/*.txt ~/research/outside/out/ 2>/dev/null
cp -p $S/rig/*.sh $S/rig/*.ts $S/rig/*.json ~/research/outside/rig/ 2>/dev/null
for f in $S/carry/*.mem $S/far/*.mem; do [ "$(stat -c %s "$f")" -lt 100000 ] && cp -p "$f" ~/research/outside/files/; done 2>/dev/null
ls ~/research/outside/out | wc -l
