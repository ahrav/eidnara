#!/bin/sh
# Seat h451: builds the prototype as the checkout holds it, puts it under the daemon, and runs every run of the
# prototype again on it, for both corpora, with the tip's gateway beside it where a run compares the two.
set -eu
S=/data/tsw/tmp/h451.JoHMTH
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout
git rev-parse HEAD
git status --short
cargo build --release -p daemon --bin eidnara-host --locked 2>&1 | tail -1
bun run payload:release 2>&1 | tail -1
rm -rf $S/proto-payload
cp -a packages/host-linux-x64-gnu $S/proto-payload
H="env -i PATH=/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/cfg XDG_DATA_HOME=$S/d1"
$H $S/proto-payload/payload/bin/eidnara-host stop | cut -c1-90
digest=$(head -c -1 $S/proto-payload/payload-manifest.json | sha256sum | cut -d ' ' -f 1)
echo "payload-manifest digest $digest"
sha256sum $S/proto-payload/payload/bin/eidnara-host
$H $S/proto-payload/payload/bin/eidnara-host start --payload-dir $S/proto-payload --payload-manifest-digest "$digest" < /dev/null | cut -c1-90
cd /home/tsw/research/outside
P=$S/proto-payload/payload/bin/eidnara-host
T=$S/tip-payload/payload/bin/eidnara-host
for corpus in corpus corpus-b; do
  export H451_CORPUS=$corpus
  bun drive.ts proto-tip $S/d1 $P --per-source
  bun drive.ts proto-sources $S/d1 $P EIDNARA_PROTOTYPE_MERGE=sources
  bun drive.ts proto-rr-a $S/d1 $P EIDNARA_PROTOTYPE_MERGE=round-robin
  bun drive.ts proto-rr-b $S/d1 $P EIDNARA_PROTOTYPE_MERGE=round-robin
  bun drive.ts proto-ls-a $S/d1 $P EIDNARA_PROTOTYPE_MERGE=least-served
  bun drive.ts proto-ls-b $S/d1 $P EIDNARA_PROTOTYPE_MERGE=least-served
done
export H451_CORPUS=corpus
bun drive.ts v1-tipgw $S/d1 $T --v1
bun drive.ts v1-proto-ls $S/d1 $P --v1 EIDNARA_PROTOTYPE_MERGE=least-served
bun drive.ts rev-tipgw $S/d1 $T --reverse
bun drive.ts rev-v1-tipgw $S/d1 $T --reverse --v1
bun drive.ts rev-proto-ls $S/d1 $P --reverse EIDNARA_PROTOTYPE_MERGE=least-served
for r in 1 2 3; do
  bun drive.ts time-$r-tipgw $S/d1 $T
  bun drive.ts time-$r-proto-tip $S/d1 $P
  bun drive.ts time-$r-proto-ls $S/d1 $P EIDNARA_PROTOTYPE_MERGE=least-served
done
date -u
