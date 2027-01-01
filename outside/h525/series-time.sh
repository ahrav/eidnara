#!/bin/sh
# Seat h525: the times of the Find of all three sources at the tip and on the prototype with its variable, one run
# behind another on a quiet host, in the order tip, prototype, prototype, tip, three rounds, against the one daemon.
set -eu
S=/data/tsw/tmp/h525.YOWu5h
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside
T=$S/tip-payload/payload/bin/eidnara-host
P=$S/proto-payload/payload/bin/eidnara-host
date -u
for r in 1 2 3; do
  bun drive.ts time-$r-tip-a $T day naive --limits=10,32
  bun drive.ts time-$r-proto-a $P day naive --limits=10,32 EIDNARA_PROTOTYPE_SHADOW=1
  bun drive.ts time-$r-proto-b $P day naive --limits=10,32 EIDNARA_PROTOTYPE_SHADOW=1
  bun drive.ts time-$r-tip-b $T day naive --limits=10,32
done
date -u
