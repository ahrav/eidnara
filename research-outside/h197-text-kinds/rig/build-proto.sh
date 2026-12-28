#!/bin/bash
# Seat h197: the prototype's build, by the README's Install steps, into a second set of tarballs and a second install.
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h197.rGOd
set -ex
tail --pid="$(cat $S/logs/proto-tests.pid)" -f /dev/null
cd $S/src
git diff --stat
cargo build --release -p daemon --bin eidnara-host --locked 2>&1 | tail -3
bun run --cwd packages/shm-native build:native
bun run build
bun run payload:release
rm -rf dist-tarballs2; mkdir -p dist-tarballs2
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination ../../dist-tarballs2)
done
mkdir -p $S/inst2
sed -e 's|dist-tarballs/|dist-tarballs2/|g' $S/inst/package.json > $S/inst2/package.json
cd $S/inst2 && npm install 2>&1 | tail -3
sha256sum $S/inst/node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json $S/inst2/node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json
echo BUILD-PROTO-DONE
