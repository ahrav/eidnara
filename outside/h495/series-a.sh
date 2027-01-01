#!/bin/sh
# Seat h495: the runs of corpus A, one behind another: the tip's gateway twice, then the prototype's with its variable
# twice, each against the one daemon of the tip's build under the seat's data root.
set -eu
S=/data/tsw/tmp/h495.ofwrpW
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside
T=$S/tip-payload/payload/bin/eidnara-host
P=$S/proto-payload/payload/bin/eidnara-host
date -u
bun drive.ts tip-a $T page,tournament,ref,doc,sentinel
bun drive.ts tip-b $T page,tournament,ref,doc,sentinel
bun drive.ts proto-a $P tournament,checked,probe EIDNARA_PROTOTYPE_TERMS=1
bun drive.ts proto-b $P tournament,checked,probe EIDNARA_PROTOTYPE_TERMS=1
bun drive.ts proto-plain $P page,tournament,ref,doc,sentinel
date -u
