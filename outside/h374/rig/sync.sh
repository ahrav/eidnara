#!/bin/bash
# Copies the rig, the records and the requests as filed from the seat's scratch into outside/h374/ of the checkout
# (seat h374). The commit and the push are made by hand behind it.
S=/data/tsw/tmp/h374.zWOxLu
D=/data/tsw/checkout/outside/h374
mkdir -p $D/rig $D/records/hooklog $D/records/cc $D/requests
cp $S/rig/*.sh $S/rig/*.ts $S/rig/*.json $D/rig/
for f in $S/hooklog/*.jsonl; do
  b=$(basename $f)
  if [ "$(stat -c %s $f)" -gt 1000000 ]; then gzip -c $f > $D/records/hooklog/$b.gz; rm -f $D/records/hooklog/$b; else cp $f $D/records/hooklog/; fi
done
cp $S/out/cc/* $D/records/cc/
for f in time-1.tsv time-2.tsv table-reads.txt leased-system.txt build-cargo.log build-rest.log install.log probe-work.txt build-cargo-tip.log build-rest-tip.log install-tip.log hold-16.txt hold-16b.txt tty-1.screen.txt tty-2.screen.txt tty-3.screen.txt tty-4.screen.txt tty-5.screen.txt tty-11.screen.txt tty-12.screen.txt tty-13-origin.screen.txt tty-14.screen.txt tty-15.screen.txt tty-16.screen.txt tty-17.screen.txt tty-18.screen.txt tty-19.screen.txt tty-20.screen.txt tty-21.screen.txt tty-2-reads.txt pi-named-block.txt pi-install.log paraphrase-3.txt paraphrase-8.txt paraphrase-32.txt; do [ -f $S/out/$f ] && cp $S/out/$f $D/records/; done
rm -rf $D/records/broken $D/records/runaway; cp -r $S/out/broken $D/records/broken; cp -r $S/out/runaway $D/records/runaway
gzip -f $D/records/runaway/*.jsonl 2>/dev/null
(cd $S/peer && tar czf $D/records/peer-logs-cited.tar.gz $(ls logs/*.jsonl | grep -v -E 'logs/(fill-|time-)'))
for f in $S/peer/logs/fill-*.jsonl $S/peer/logs/time-*.jsonl; do jq -c --arg cell "$(basename $f .jsonl)" '{cell:$cell, at, caller, model, agent, bytes, messages, ntools:(.tools|length), reply:(.reply|tostring|.[0:200])}' $f; done | gzip -c > $D/records/peer-bulk-nobody.jsonl.gz
cp ~/requests/OUTSIDE-explore-*.md $D/requests/
du -sh $D | cut -f1
