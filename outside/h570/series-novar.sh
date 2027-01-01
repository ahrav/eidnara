#!/bin/sh
# Seat h570: the time of the prototype's build without its variable against the tip's, on identical lines (road
# `stated`, the principal h570-rest) against the one quiet daemon, in the order tip, prototype's build, prototype's
# build, tip, two rounds.
set -eu
S=/data/tsw/tmp/h570.Nm0296
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside
T=$S/tip-payload/payload/bin/eidnara-host
P=$S/proto/bin/eidnara-host
L=--limits=10,32
date -u
for r in 1 2; do
  bun drive.ts novar-$r-tip-a $T h570-rest 2302 stated $L
  bun drive.ts novar-$r-build-a $P h570-rest 2302 stated $L
  bun drive.ts novar-$r-build-b $P h570-rest 2302 stated $L
  bun drive.ts novar-$r-tip-b $T h570-rest 2302 stated $L
done
date -u
