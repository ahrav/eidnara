#!/bin/bash
# Seat h425: the rig, the records and the requests as filed, copied into the seat's directory of its own branch.
# The scripted model's request logs stay out (they hold each harness's own prompt); `digest/` holds what they show.
S=/data/tsw/tmp/h425.NqDb
D=/data/tsw/checkout/outside/h425
mkdir -p $D/rig $D/out $D/digest $D/requests
cp $S/rig/*.ts $S/rig/*.sh $S/rig/*.mjs $S/rig/*.json $D/rig/ 2>/dev/null
PATH=/usr/bin:/bin bun $S/rig/digest.ts $S/out $S/digest > /dev/null
cp $S/digest/*.json $D/digest/
for f in $S/out/*; do case "$f" in *-peer.jsonl|*/peer.jsonl|*/peer.log|*.log.in) ;; *) cp "$f" $D/out/ ;; esac; done
cp /home/tsw/requests/OUTSIDE-use-*.md $D/requests/ 2>/dev/null
[ -f $S/README.md ] && cp $S/README.md $D/README.md
du -sh $D | cut -f1
