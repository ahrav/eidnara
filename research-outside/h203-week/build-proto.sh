#!/bin/bash
# Seat h203: the prototype's build, behind the change in the checkout: release daemon, payload, the host package's tarball, an install of its own.
export PATH=/opt/node/line-24/bin:$PATH
set -ex
S=/data/tsw/tmp/h203.7HmyZL
cd /data/tsw/checkout
cargo build --release --locked -p daemon --bin eidnara-host
bun run payload:release
mkdir -p $S/tarballs-proto
(cd packages/host-linux-x64-gnu && npm pack --pack-destination $S/tarballs-proto)
for t in cli opencode pi shm-native; do cp $S/tarballs/eidnara-$t-0.1.0.tgz $S/tarballs-proto/; done
mkdir -p $S/inst-proto
sed "s|$S/tarballs/|$S/tarballs-proto/|g" $S/inst/package.json > $S/inst-proto/package.json
cd $S/inst-proto
env -i bash -c '. /home/tsw/research/outside/rig/env.sh && npm install --no-audit --no-fund 2>&1 | tail -3'
sha256sum $S/inst/node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json $S/inst-proto/node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json
echo BUILD-PROTO-DONE
