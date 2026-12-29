#!/bin/bash
# Seat h237: the prototype's build behind the change in the checkout: the release daemon, the plugins, the payload,
# five tarballs and an install of its own beside the tip's.
export PATH=/opt/node/line-24/bin:$PATH
set -ex
S=$1
cd /data/tsw/checkout
cargo build --release -p daemon --bin eidnara-host --locked
bun run build
bun run payload:release
rm -rf $S/tarballs-proto $S/inst-proto
mkdir -p $S/tarballs-proto $S/inst-proto
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination $S/tarballs-proto > /dev/null 2>&1)
done
ls -la $S/tarballs-proto
sed "s|$S/tarballs/|$S/tarballs-proto/|g" $S/inst/package.json > $S/inst-proto/package.json
cd $S/inst-proto
env -i bash -c ". $S/env.sh && npm install --no-audit --no-fund 2>&1 | tail -3"
sha256sum $S/inst/node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json $S/inst-proto/node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json
echo BUILD-PROTO-DONE
