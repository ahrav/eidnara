#!/bin/sh
# Seat h495: the runs of the second remote (corpus-c, every commit of the merged pull requests), every tenth question:
# the tip's gateway twice, the prototype's with its variable twice, and the roads that ship no text on the first corpus.
set -eu
S=/data/tsw/tmp/h495.ofwrpW
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside
T=$S/tip-payload/payload/bin/eidnara-host
P=$S/proto-payload/payload/bin/eidnara-host
date -u
bun drive.ts proto-sig-a $P tournament,signature EIDNARA_PROTOTYPE_TERMS=1
bun drive.ts proto-sig-b $P tournament,signature EIDNARA_PROTOTYPE_TERMS=1
export H495_CORPUS=corpus-c
bun drive.ts c-tip-a $T page,tournament,ref,doc,sentinel --every=10
bun drive.ts c-tip-b $T page,tournament,ref,doc,sentinel --every=10
bun drive.ts c-proto-a $P tournament,checked,probe,signature --every=10 EIDNARA_PROTOTYPE_TERMS=1
bun drive.ts c-proto-b $P tournament,checked,probe,signature --every=10 EIDNARA_PROTOTYPE_TERMS=1
date -u
