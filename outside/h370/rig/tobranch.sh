#!/bin/bash
# tobranch.sh: the rig, the records and the requests of the seat into outside/h370/ of the checkout (seat h370).
S=/data/tsw/tmp/h370.YO45xI
D=/data/tsw/checkout/outside/h370
mkdir -p $D/rig $D/out/blocks $D/files $D/requests
cp -p $S/t/branch-README.md $D/README.md
cp -p $S/rig/*.sh $S/rig/*.ts $S/rig/*.json $D/rig/
cp -p $S/out/*.log $S/out/*.txt $S/out/stage.jsonl $S/out/stage-2304.jsonl $S/out/diffs.tar.xz $S/out/dumps.tar.xz $D/out/
cp -p $S/logs/checks.out $D/out/checks.out
cp -p $S/out/blocks/*.block.txt $D/out/blocks/
for f in $S/carry/*.mem; do [ "$(stat -c %s "$f")" -lt 100000 ] && cp -p "$f" $D/files/; done
cp -p ~/requests/OUTSIDE-use-*.md $D/requests/
rm -rf ~/research/outside/out ~/research/outside/rig ~/research/outside/files ~/research/outside/requests
cp -rp $D/out $D/rig $D/files $D/requests ~/research/outside/
cp -p $D/README.md ~/research/outside/README.md
du -sh $D ~/research/outside | tr '\n' ' '; find $D -type f | wc -l
