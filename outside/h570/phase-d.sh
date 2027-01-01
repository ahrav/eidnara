#!/bin/sh
# Seat h570, phase D: the lag series. Six indexes more, each handed in whole at an instant 1, 3, 6, 12, 48 and 96 hours
# ahead of the questions (with its mark), each under a principal of its own, and every question at limits 10 and 32
# against each: the tip's plain Find and the read of the mark, and the prototype's word with 2302 stated.
# Then, for the cost of being sure with no mark: the level index's whole hand-in sent again.
set -eu
S=/data/tsw/tmp/h570.Nm0296
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside
T=$S/tip-payload/payload/bin/eidnara-host
P=$S/proto/bin/eidnara-host
V=EIDNARA_PROTOTYPE_LEVEL_MARK=zqlevelmarkh570
L=--limits=10,32
one() { # <hours> <ISO instant>
  ( bun handin.ts $T h570-lag-$1 $2 ledgers/lag-$1.json
    bun drive.ts lag-$1-tip $T h570-lag-$1 2302 plain,probe $L
    bun drive.ts lag-$1-proto $P h570-lag-$1 2302 stated $L $V ) &
}
date -u
one 1 2026-12-31T23:00:00Z
one 3 2026-12-31T21:00:00Z
one 6 2026-12-31T18:00:00Z
wait
one 12 2026-12-31T12:00:00Z
one 48 2026-12-30T00:00:00Z
one 96 2026-12-28T00:00:00Z
wait
date -u
