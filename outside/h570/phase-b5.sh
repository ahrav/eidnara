#!/bin/sh
# Seat h570, phase B4b and B5. B4b: the cut hand-in is taken up again from the store's own mark and checked. B5: the
# daemon is stopped, the data root of the questions' instant is set aside, the operator's copy of a day before is put
# back whole, and the daemon is started. The host's own lists (ledgers/rest.json, ledgers/level.json) still say that
# the indexes of h570-rest and h570-level are level at position 2302.
set -eu
S=/data/tsw/tmp/h570.Nm0296
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside
T=$S/tip-payload/payload/bin/eidnara-host
P=$S/proto/bin/eidnara-host
V=EIDNARA_PROTOTYPE_LEVEL_MARK=zqlevelmarkh570
L=--limits=10,32
host() { env -i PATH=/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/cfg XDG_DATA_HOME=$S/d1 $T "$@"; }
date -u
echo "== B4b: the cut hand-in, taken up from the store's mark"
bun handin.ts $T h570-cut 2027-01-01T00:00:00Z ledgers/cut.json --from-mark
bun drive.ts cut-healed-proto $P h570-cut 2302 stated $L $V
echo "== B5: the copy of a day before is put back"
host stop
host status || true
test -d $S/d1-level && { echo "d1-level stands already"; exit 1; }
mv $S/d1 $S/d1-level
cp -a $S/copy-day $S/d1
host start < /dev/null
host status
date -u
( bun drive.ts restored-tip $T h570-rest 2302 plain,stated,probe $L
  bun drive.ts restored-proto $P h570-rest 2302 stated $L $V ) &
( bun drive.ts absent-tip $T h570-level 2302 plain,stated,probe $L
  bun drive.ts absent-proto $P h570-level 2302 stated $L $V ) &
wait
echo "== the contract's road behind the restore: the host's own list says level, so the batch is empty"
cp ledgers/rest.json ledgers/rest-before-heal.json
bun handin.ts $T h570-rest 2027-01-01T00:00:00Z ledgers/rest.json --from-ledger --no-mark
bun drive.ts restored-list-proto $P h570-rest 2302 stated $L $V
echo "== the mark's road behind the restore: the batch starts where the store's mark stands"
bun handin.ts $T h570-rest 2027-01-01T00:00:00Z ledgers/rest.json --from-mark
bun drive.ts restored-healed-proto $P h570-rest 2302 stated $L $V
echo "== the index that the restored store never held, handed in from the mark's word (no mark: a whole hand-in)"
bun handin.ts $T h570-level 2027-01-01T00:00:00Z ledgers/level.json --from-mark
bun drive.ts absent-healed-proto $P h570-level 2302 stated $L $V
date -u
