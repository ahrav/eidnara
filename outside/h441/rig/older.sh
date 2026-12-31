#!/bin/bash
# h441 rig: the release before the newest one, eidnara-2026.12.28.4, through the same install directory, and one day with the list on it.
S=/data/tsw/tmp/h441.9R0oCF
export PATH=/opt/node/line-24/bin:$PATH
for U in q r p o; do (cd $S/$U/w && $S/${U}env.sh eidnara daemon stop > $S/run/old-$U-stop1.txt 2>&1); done
kill "$(cat $S/rig/peer.pid)"; sleep 1; mv $S/rig/peer.jsonl $S/run/peer-tip2-whole.jsonl
cd $S/src && git checkout -q eidnara-2026.12.28.4 || exit 1
git log --oneline -1
$S/rig/build.sh > $S/build-old.log 2>&1 || { echo "BUILD FAILED"; tail -5 $S/build-old.log; exit 2; }
mkdir -p $S/tar-old && cp $S/src/dist-tarballs/*.tgz $S/tar-old/
cd $S/inst && rm -rf node_modules package-lock.json && npm install > $S/run/old-npm-install.txt 2>&1
sha256sum node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json
cd $S/src/packages/e2e-tests && (nohup bun $S/rig/peer.ts > $S/rig/peer.out 2>&1 & echo $! > $S/rig/peer.pid); sleep 4; cat $S/rig/peer.out
for U in p o; do (cd $S/$U/w && $S/${U}env.sh eidnara daemon stop > $S/run/old-$U-stop2.txt 2>&1); done
cd $S/p/w && $S/penv.sh pi install "$S/inst/node_modules/@eidnara/pi" > $S/run/old-p-pi-install.txt 2>&1; $S/penv.sh eidnara doctor --harness pi --force > $S/run/old-p-doctor-force.txt 2>&1
(sleep 5; for i in $(seq 1 14); do printf '\r'; sleep 1.5; done) | timeout 90 script -q -e -c "$S/penv.sh eidnara setup --harness pi" $S/run/old-p-setup.typescript > /dev/null 2>&1
cd $S/o/w && (sleep 6; for i in $(seq 1 40); do printf '\r'; sleep 2; done) | timeout 120 script -q -e -c "$S/oenv.sh eidnara setup --harness opencode" $S/run/old-o-setup.typescript > /dev/null 2>&1
cd $S
H415_FILLER=2 $S/rig/batch441.sh p sa &
H415_FILLER=2 $S/rig/batch441.sh o sa &
wait
echo OLDER-DONE
