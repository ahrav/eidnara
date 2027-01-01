#!/bin/sh
# Seat h570, phase B1 to B3: the level index, the delta that brings the day-old index level (by the host's own list,
# which agrees with the store here), and a delta that is cut by the end of the gateway's process behind 46 writes.
set -eu
S=/data/tsw/tmp/h570.Nm0296
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside
T=$S/tip-payload/payload/bin/eidnara-host
date -u
bun handin.ts $T h570-level 2027-01-01T00:00:00Z ledgers/level.json
bun handin.ts $T h570-rest 2027-01-01T00:00:00Z ledgers/rest.json --from-ledger
cp ledgers/cut.json ledgers/cut-before.json
bun handin.ts $T h570-cut 2027-01-01T00:00:00Z ledgers/cut.json --from-ledger --cut=46
date -u
