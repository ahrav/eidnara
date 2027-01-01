#!/bin/sh
# Seat h570: the times, one run behind another on a quiet host against the one daemon, under the principal h570-rest
# (level, its mark at 2302): the tip's gateway and the prototype's with its variable on the same lines (road `stated`),
# in the order tip, prototype, prototype, tip, three rounds; and once a round the tip's plain Find, the probe and the read.
set -eu
S=/data/tsw/tmp/h570.Nm0296
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside
T=$S/tip-payload/payload/bin/eidnara-host
P=$S/proto/bin/eidnara-host
V=EIDNARA_PROTOTYPE_LEVEL_MARK=zqlevelmarkh570
L=--limits=10,32
date -u
for r in 1 2 3; do
  bun drive.ts time-$r-tip-a $T h570-rest 2302 stated $L
  bun drive.ts time-$r-proto-a $P h570-rest 2302 stated $L $V
  bun drive.ts time-$r-proto-b $P h570-rest 2302 stated $L $V
  bun drive.ts time-$r-tip-b $T h570-rest 2302 stated $L
  bun drive.ts time-$r-plain $T h570-rest 2302 plain,probe,read $L
done
date -u
