#!/bin/bash
# README build steps, in order, at the tip clone.
set -x
export PATH=/opt/node/line-24/bin:$PATH
cd "$(dirname "$0")/tip" || exit 1
date -u
bun install --frozen-lockfile || exit 11
cargo build --release -p daemon --bin eidnara-host --locked || exit 12
bun run --cwd packages/shm-native build:native || exit 13
bun run build || exit 14
bun run inputs:fetch || exit 15
bun run payload:release || exit 16
mkdir -p dist-tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination ../../dist-tarballs) || exit 17
done
date -u
echo BUILD-DONE
