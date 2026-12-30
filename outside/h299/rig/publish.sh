#!/bin/bash
# Seat h299: copies the rig and the records into the checkout's outside/h299/ and into ~/research/outside/h299/, and
# commits the directory on the seat's branch: publish.sh "<commit subject>"
S=/data/tsw/tmp/h299.VbNU
C=/data/tsw/checkout
D=$C/outside/h299
rm -rf "$D" && mkdir -p "$D/rig" "$D/requests"
cp $S/rig/*.ts $S/rig/*.sh $S/rig/*.json "$D/rig/"
cp $S/rig/README.md "$D/README.md"
cp /home/tsw/research/outside/h299/reference.md "$D/reference.md"
for round in out out-proto out-proto-a out-proto1 out-batch3-loaded out-batch2 out-batch1; do
  [ -d "$S/$round" ] || continue
  mkdir -p "$D/$round"
  find "$S/$round" -maxdepth 1 -type f \( -name '*.json' -o -name '*.log' -o -name '*.txt' \) -exec cp {} "$D/$round/" \;
done
# Every request the scripted model was sent, by round.
(cd $S && ls -d peer-s* > /dev/null 2>&1 && tar -czf "/home/tsw/research/outside/h299-peer-logs-round3.tar.gz" $(ls -d peer-s*/logs | grep -v -e "-p/logs" -e "-q/logs"))
(cd $S && ls -d peer-s*-p > /dev/null 2>&1 && tar -czf "/home/tsw/research/outside/h299-peer-logs-proto.tar.gz" $(ls -d peer-s*-p/logs peer-s*-q/logs))
[ -d $S/out-batch2/peer ] && tar -czf "/home/tsw/research/outside/h299-peer-logs-round2.tar.gz" -C $S/out-batch2 peer
cp $S/build.log "$D/out/build-tip.log" 2>/dev/null
cp $S/build-proto.log "$D/out-proto/build-proto.log" 2>/dev/null
cp $S/proto-tests-opencode.log $S/proto-tests-pi.log $S/proto-clippy.log $S/proto-cargo-test.log "$D/out-proto/" 2>/dev/null
cp /home/tsw/requests/OUTSIDE-explore-*.md "$D/requests/" 2>/dev/null
[ -d $S/out-tui ] && cp -r $S/out-tui "$D/out-tui"
mkdir -p /home/tsw/research/outside/h299
rsync -a --delete --exclude reference.md --exclude 'peer-logs-*.tar.gz' --exclude result-draft.md "$D/" /home/tsw/research/outside/h299/ 2>/dev/null || cp -r "$D/." /home/tsw/research/outside/h299/
cp "$D/reference.md" /home/tsw/research/outside/h299/reference.md 2>/dev/null
du -sh "$D" /home/tsw/research/outside/h299
cd $C && git add outside/h299 && git -c user.name="eid-1 outside seat h299" -c user.email=h299@example.invalid commit -q -m "$1" && git log --oneline -1
