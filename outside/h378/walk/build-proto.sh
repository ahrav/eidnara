#!/bin/bash
# Seat h378: the prototype's build and install, by the README's steps, into a second pair of directories.
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 9
step() { echo "=== $(date -u +%H:%M:%S) $*"; }
step "cargo build"; cargo build --release -p daemon --bin eidnara-host --locked || exit 2
step "payload:release"; bun run payload:release || exit 6
step "pack"; mkdir -p /data/tsw/tmp/h378.Y28aEd/dist-tarballs-proto
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination /data/tsw/tmp/h378.Y28aEd/dist-tarballs-proto) || exit 7
done
step "install"; mkdir -p /data/tsw/tmp/h378.Y28aEd/install-proto && cd /data/tsw/tmp/h378.Y28aEd/install-proto || exit 8
sed 's|/dist-tarballs/|/dist-tarballs-proto/|g' /data/tsw/tmp/h378.Y28aEd/install/package.json > package.json
npm install || exit 8
sha256sum node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json
step "transform tests"; cd /data/tsw/checkout && cargo test -p daemon --lib --locked transform::tests > /data/tsw/tmp/h378.Y28aEd/logs/test-transform.log 2>&1; echo "transform tests exit $?"
step "done"; echo BUILD_OK
