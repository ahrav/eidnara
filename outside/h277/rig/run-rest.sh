#!/bin/bash
# Seat h277: behind the typed cells, the cell of two new opposite rules, then the cells of a memory kept for one person.
S=/data/tsw/tmp/h277.Cm7obu
cd $S/rig || exit 9
tail --pid="$(cat $S/run-typed.pid)" -f /dev/null
./run-all.sh rule-new-other-words
./run-own.sh own-correct-correct own-erase-correct own-mark-correct
echo "REST-DONE $(date -u +%T)"
