#!/bin/bash
# Seat h203: a build of the tree with ideas 2 and 3 of the scan-receipt finding applied (not committed), for one run.
export PATH=/opt/node/line-24/bin:$PATH
set -ex
S=/data/tsw/tmp/h203.7HmyZL
cd /data/tsw/checkout
cargo build --release --locked -p daemon --bin eidnara-host
bun run payload:release
mkdir -p $S/tarballs-proto2
(cd packages/host-linux-x64-gnu && npm pack --pack-destination $S/tarballs-proto2)
for t in cli opencode pi shm-native; do cp $S/tarballs/eidnara-$t-0.1.0.tgz $S/tarballs-proto2/; done
mkdir -p $S/inst-proto2
sed "s|$S/tarballs/|$S/tarballs-proto2/|g" $S/inst/package.json > $S/inst-proto2/package.json
cd $S/inst-proto2
env -i bash -c '. /home/tsw/research/outside/rig/env.sh && npm install --no-audit --no-fund 2>&1 | tail -3'
sha256sum $S/inst-proto2/node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json
echo BUILD-PROTO2-DONE
