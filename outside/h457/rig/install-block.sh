#!/bin/bash
# The README's Install block at the tip, less `bun run inputs:fetch` (the eight locked inputs stand in target/host-inputs, taken from the release's host tarball and checked by the lock's sums).
set -x
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
node --version; bun --version
bun install --frozen-lockfile || exit 11
bun run --cwd packages/shm-native build:native || exit 12
bun run build || exit 13
bun run payload:release || exit 14
mkdir -p dist-tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination ../../dist-tarballs) || exit 15
done
CARGO_INCREMENTAL=0 cargo build -p daemon --example search_admission_records --features direct-host-fixture --locked || exit 16
echo INSTALL-BLOCK-DONE
