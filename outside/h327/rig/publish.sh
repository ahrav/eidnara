#!/bin/bash
# Copies the seat's rig and records into the checkout's outside/h327/ and into ~/research/outside/h327/, and commits.
# publish.sh "<commit message>"
S=/data/tsw/tmp/h327.plUT
C=/data/tsw/checkout
D=$C/outside/h327
rm -rf $D; mkdir -p $D/rig $D/out $D/requests
cp $S/rig/README.md $D/README.md
for f in walk.ts lib.ts table.ts lane.sh lane2.sh tui-b.sh tui-c2.sh sum.sh publish.sh peer2.ts eventstream.ts tty.ts host_task.rs killcell.sh mkhome.sh setup-home.sh pe.sh steps-pi6.json steps-oc3.json steps-pi-keep.json; do cp $S/rig/$f $D/rig/; done
cp $S/build.sh $D/rig/build.sh
cp $S/rig/readme-update-steps.patch $S/rig/compare.sh $D/rig/ && mv $D/rig/readme-update-steps.patch $D/readme-update-steps.patch
(cd $S/out && for f in *.json *.log *.txt; do [ -f "$f" ] && cp "$f" $D/out/; done)
for d in $S/out/*/; do d=$(basename $d); case $d in *-logs) mkdir -p $D/out/$d; cp $S/out/$d/daemon.log $D/out/$d/ 2>/dev/null;; *) cp -r $S/out/$d $D/out/;; esac; done
tar -czf $D/peer-logs.tar.gz -C $S $(cd $S && ls -d peer-*/logs 2>/dev/null)
cp /home/tsw/requests/OUTSIDE-use-*.md $D/requests/
mkdir -p /home/tsw/research/outside; rm -rf /home/tsw/research/outside/h327; cp -r $D /home/tsw/research/outside/h327
cp $S/build-R.log $S/build-N.log $S/build-T.log $S/cli-test.log /home/tsw/research/outside/h327/ 2>/dev/null
cd $C && git add outside/h327 && git -c user.name="eid-1 outside seat h327" -c user.email=h327@example.invalid commit -q -m "$1" && git log --oneline -1 && du -sh $D
