#!/bin/bash
# Copies the seat's rig, tables, small records and requests into the checkout's outside/h509/ (seat h509): bash pack.sh
# The large records (each run's stream, the scripted model's logs, the build logs) go into records.tar.gz.
S=/data/tsw/tmp/h509.sBC2w0
D=/data/tsw/checkout/outside/h509
rm -rf $D/rig $D/out $D/requests $D/records.tar.gz
mkdir -p $D/rig $D/out $D/requests
cp $S/rig/* $D/rig/
rm -f $D/rig/add-second-walk.sh $D/rig/walk2.sh $D/rig/plain2.sh $D/rig/edit-pi-run.ts $D/rig/build.sh $D/rig/real-run-n.sh
for f in $S/out/*.txt $S/out/*.tsv $S/out/runs-*.jsonl $S/out/*.diff $S/out/*.log $S/out/*.err $S/out/*.md; do [ -f "$f" ] && cp "$f" $D/out/; done
[ -f $S/lead/apply.ts ] && cp $S/lead/apply.ts $D/rig/lead-apply.ts
[ -f $S/proto-b/apply.ts ] && cp $S/proto-b/apply.ts $D/rig/proto-b-apply.ts
dirs=""; for d in out/real out/proto out/armc out/native out/lead out/q2 out/q3 out/pi out/cc out/claude-mcp-logs out/seed peer-a/logs logs; do [ -d $S/$d ] && dirs="$dirs $d"; done
tar -czf $D/records.tar.gz -C $S $dirs
cp ~/requests/OUTSIDE-use-*.md $D/requests/
du -sh $D $D/records.tar.gz; find $D -type f | wc -l
