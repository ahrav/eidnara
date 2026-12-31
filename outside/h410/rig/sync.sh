#!/bin/bash
# Seat h410: copies the rig, the records and the requests as filed into the checkout's outside/h410 (the seat's own branch).
S=/data/tsw/tmp/h410.rwXr
D=/data/tsw/checkout/outside/h410
mkdir -p $D/rig $D/out $D/requests
cp $S/rig/*.ts $S/rig/*.sh $S/rig/*.json $D/rig/
cp $S/build.sh $D/rig/build.sh
# the records: one JSON a cell, the whole screens of setup and the doctor, the lanes' logs
rsync -a --delete --exclude '*.pid' $S/out/ $D/out/
# what the scripted model was sent, by cell (a request over 64 KB stands there with its sizes and the head of each message)
tar -C $S -czf $D/peer-logs.tar.gz $(cd $S && ls -d peer-L*/logs peer/logs 2>/dev/null)
# the stores' small leftovers that the cells kept: the daemon's and the plugins' logs (no store file)
tar -C $S/keep -czf $D/logs-kept.tar.gz $(cd $S/keep && find . -name '*.log*' | sed 's|^\./||')
cp ~/requests/OUTSIDE-use-*.md $D/requests/ 2>/dev/null
# the daemon-command cells keep their plugin logs
for c in rs-pi91 rs-pi12 rs-oc195 rs-oc196; do for f in $S/t/$c/eidnara-*/*/eidnara.log; do [ -f "$f" ] && cp "$f" $D/out/$c/plugin.log; done; done
du -sh $D
