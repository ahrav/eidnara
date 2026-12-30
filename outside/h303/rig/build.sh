#!/bin/bash
# README Install block, at the tip, in the scratch clone.
export PATH=/opt/node/line-24/bin:$PATH
set -x
cd /data/tsw/tmp/h303.0aRkP9/src || exit 9
date -u
bun install --frozen-lockfile || exit 1
cargo build --release -p daemon --bin eidnara-host --locked || exit 2
bun run --cwd packages/shm-native build:native || exit 3
bun run build || exit 4
bun run inputs:fetch || exit 5
bun run payload:release || exit 6
mkdir -p dist-tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination ../../dist-tarballs) || exit 7
done
date -u
echo BUILD-DONE
