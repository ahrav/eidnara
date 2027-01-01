#!/bin/sh
# Seat h495: the service as a database (a SQLite table) beside the driver's own scan, both remotes, twice each.
set -eu
S=/data/tsw/tmp/h495.ofwrpW
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside
T=$S/tip-payload/payload/bin/eidnara-host
date -u
bun drive.ts sql-tip-a $T doc,sqldoc,tournament
bun drive.ts sql-tip-b $T doc,sqldoc,tournament
H495_CORPUS=corpus-c bun drive.ts c-sql-tip-a $T doc,sqldoc,tournament --every=10
H495_CORPUS=corpus-c bun drive.ts c-sql-tip-b $T doc,sqldoc,tournament --every=10
date -u
