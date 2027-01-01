#!/bin/sh
# Seat h570, phase A: the indexes of a day before under three principals, the second workspace with its memories and
# its level index, then the daemon stopped and the data root copied whole (the operator's copy of a day before).
set -eu
S=/data/tsw/tmp/h570.Nm0296
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside
T=$S/tip-payload/payload/bin/eidnara-host
host() { env -i PATH=/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/cfg XDG_DATA_HOME=$S/d1 $T "$@"; }
date -u
bun handin.ts $T h570-day 2026-12-31T00:00:00Z ledgers/day.json
bun handin.ts $T h570-rest 2026-12-31T00:00:00Z ledgers/rest.json
bun handin.ts $T h570-cut 2026-12-31T00:00:00Z ledgers/cut.json
H570_WORKSPACE=ws-h570-del bun seed.ts $T /home/tsw/research/outside/seeded-del.json
H570_WORKSPACE=ws-h570-del bun handin.ts $T h570-del 2027-01-01T00:00:00Z ledgers/del.json
host stop
host status || true
test -d $S/copy-day && { echo "the copy stands already"; exit 1; }
cp -a $S/d1 $S/copy-day
du -sh $S/d1 $S/copy-day
host start < /dev/null
host status
date -u
