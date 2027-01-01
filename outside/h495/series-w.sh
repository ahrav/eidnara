#!/bin/sh
# Seat h495: three runs more through the tip's gateway: the road of a host that asks its tracker with the question's
# words (a page of 100 and of 1,024, the newest first) on both remotes, and a version 1 binding on the first remote.
set -eu
S=/data/tsw/tmp/h495.ofwrpW
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside
T=$S/tip-payload/payload/bin/eidnara-host
date -u
bun drive.ts w-tip-a $T words100,words1024,tournament
bun drive.ts w-tip-b $T words100,words1024,tournament
bun drive.ts v1-tip $T page,doc,tournament --every=5 --v1
H495_CORPUS=corpus-c bun drive.ts c-w-tip-a $T words100,words1024,tournament --every=10
H495_CORPUS=corpus-c bun drive.ts c-w-tip-b $T words100,words1024,tournament --every=10
date -u
