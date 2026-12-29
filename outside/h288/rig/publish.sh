#!/bin/bash
# Copies the seat's rig and records into the checkout's outside/h288/ and into ~/research/outside/, and commits.
S=/data/tsw/tmp/h288.RugW
C=/data/tsw/checkout
mkdir -p $C/outside/h288/rig $C/outside/h288/out /home/tsw/research/outside
cp $S/rig/*.ts $S/rig/*.sh $S/rig/*.json $S/rig/host_task.rs $C/outside/h288/rig/
rm -f $C/outside/h288/rig/cell.ts.v1 $C/outside/h288/rig/cell.ts.v2
(cd $S/out && find . -maxdepth 1 -name '*.json' -o -maxdepth 1 -name '*.log' -o -maxdepth 1 -name '*.txt' | sed 's|^\./||' | while read f; do cp "$f" $C/outside/h288/out/; done)
for d in $S/out/*/; do d=$(basename $d); case $d in *-logs) ;; *) cp -r $S/out/$d $C/outside/h288/out/;; esac; done
for d in $S/out/*-logs; do [ -d "$d" ] && mkdir -p $C/outside/h288/out/$(basename $d) && cp $d/daemon.log $d/daemon-status.txt $C/outside/h288/out/$(basename $d)/ 2>/dev/null; done
tar -czf $C/outside/h288/peer-logs.tar.gz -C $S $(cd $S && ls -d peer-*/logs peer-*/logs-* 2>/dev/null)
cp $S/build-release.log $S/build-tip.log $C/outside/h288/out/ 2>/dev/null
[ -f $S/rig/README.md ] && cp $S/rig/README.md $C/outside/h288/README.md
[ -f $S/rig/readme-sentence.patch ] && cp $S/rig/readme-sentence.patch $C/outside/h288/
[ -d /home/tsw/requests ] && mkdir -p $C/outside/h288/requests && cp /home/tsw/requests/OUTSIDE-use-*.md $C/outside/h288/requests/
rm -rf /home/tsw/research/outside/h288 /home/tsw/research/outside/out /home/tsw/research/outside/rig && cp -r $C/outside/h288 /home/tsw/research/outside/h288 && cp -r $C/outside/h288/out /home/tsw/research/outside/out && cp -r $C/outside/h288/rig /home/tsw/research/outside/rig
cd $C && git add outside/h288 && git -c user.name="eid-1 outside seat h288" -c user.email=h288@example.invalid commit -q -m "$1" && git log --oneline -1
