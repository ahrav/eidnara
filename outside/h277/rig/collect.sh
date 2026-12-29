#!/bin/bash
# Seat h277: copies the rig and the records to the seat's branch directory and to ~/research/outside/h277.
# Usage: collect.sh <target directory>
S=/data/tsw/tmp/h277.Cm7obu
T=$1
mkdir -p "$T/rig" "$T/out/cells" "$T/out/probes" "$T/requests"
cp $S/README.md "$T/README.md"
cp $S/rig/*.ts $S/rig/*.sh $S/rig/*.json "$T/rig/"
cp $S/out/summary.md $S/out/counts.txt $S/out/counts-all.txt $S/out/explore1.txt $S/out/prototype-earlier-version-refusal.patch "$T/out/"
cp $S/out/*.log "$T/out/" 2>/dev/null
cp $S/out/cells/*.json "$T/out/cells/"
cp $S/out/probes/*.json "$T/out/probes/"
cp ~/requests/OUTSIDE-use-*.md "$T/requests/"
du -sh "$T"
